# 2026-12-03 native lane audit-terminal 2/2: terminal-tests

- lane: `audit-terminal`(worktree `TAIDE-lanes/audit-terminal`, 브랜치 `lane/audit-terminal`)
- 대상 ID(재감사 판정 모두 weak): `terminal-agent-3`, `9`, `17`, `20`, `25`, `42`, `49`
- 재감사 근거: `2026-12-03-native-gate-b1-matrix-audit.md` 4절, 원자료 `2026-12-03-native-gate-b1-matrix-audit.json`의 일곱 행 항목(implementation, reach, tests, reason)을 작업 전에 읽었습니다.
- 앞 묶음(terminal-wiring, 10·74)의 미커밋 변경은 그대로 두고 이어서 작업했습니다.
- 경로 약어: `APP` = `native/taide-native-app`, `UI` = `native/taide-native-ui`.

## 1. 결과 표

| 행 | 감사 판정 | 조치 | 근거 검사 |
| --- | --- | --- | --- |
| terminal-agent-3 | weak | 검사 추가 + 원본과 다른 도색 수정 | `terminal_surface::tests::셀_그리기는_xterm_webgl처럼_색_bold_inverse_dim_hidden_밑줄_취소선을_그린다`(`APP/src/terminal_surface.rs`), 기존 `borrowed_grid의_palette_wide_nfd와_독립_scroll_선택을_그린다`(256색 표·wide) |
| terminal-agent-9 | weak | 검사 추가 + 이동량·조합 바닥 복귀 수정 | `terminal_surface::input_tests::shift_page와_입력은_xterm처럼_rows_빼기_1행씩_스크롤하고_사용자_입력과_조합은_바닥으로_돌아간다`(`APP/src/terminal-input-tests.rs`), 기존 `wheel_policy는_누적_상한_소유권과_live_mode_방향키를_보존한다`·`headless_wheel은_실제_alt_pty에_한_방향키씩_전달하고_join한다` |
| terminal-agent-17 | weak | 원본 oracle 검사 추가 + `key_input` 수정 | `terminal_surface::tests::key_encoding은_xterm_6_keyboard의_특수키_modifier_app_cursor와_ctrl_alt_문자를_보존한다`(oracle 656건 `APP/tests/fixtures/xterm-keyboard-oracle.rs`) |
| terminal-agent-20 | weak | 검사 추가 + composition view 도색 수정 | `terminal_surface::tests::조합중_preedit는_xterm_composition_view처럼_커서칸에_검은바탕_흰글자로_그리고_ime_커서를_알린다`, 위 9의 input 검사(조합 바닥 복귀), 기존 `terminal-host` `headless_surface의_measured_attach와_ime_확정은_실제_pty에_연결된다` |
| terminal-agent-25 | weak | 실제 App 검사 추가(코드 변경 없음) | `application::terminal_agent_tests::실제_app_터미널_링크_열기_실패는_원본처럼_open_link_failed_오류_toast를_한번_띄운다`(`APP/src/application-terminal-agent-tests.rs`) |
| terminal-agent-42 | weak | 통합 검사 추가(코드 변경 없음, fixture 모드 추가) | `terminal-host` `native_attach는_설정_scrollback_줄수를_줄당_512바이트_ring_예산으로_넘기고_원본_하한을_따른다`(`APP/tests/terminal-host.rs`) |
| terminal-agent-49 | weak | UI 검사 추가(코드 변경 없음) | `터미널_셸_프로필_목록은_조회중_문구_뒤_이름과_경로_행을_그리고_현재_override만_눌린_상태이며_클릭은_그_경로를_patch한다`(`UI/tests/settings-shell-profiles.rs`) |

기능표 일곱 행은 complete 로 되돌리고 비고 끝 재감사 문장을 "재감사(2026-12-03, 31-B1) 뒤 보강: …"으로 바꿨습니다.

## 2. 행별 원본 근거·구현·검사

### 2.1 terminal-agent-3 셀 렌더링

원본: `src/features/terminal/terminal-view.tsx` 262~277(`minimumContrastRatio: 1`, `drawBoldTextInBrightColors: true`)과 WebglAddon(318~328). 도색 규칙은 `node_modules/@xterm/addon-webgl/src/TextureAtlas.ts`.

- 461~489: `invisible`이면 글리프 전체(글자·밑줄·취소선)를 그리지 않음. inverse 는 색 모드·값을 먼저 맞바꾼 뒤 배경/전경을 정함.
- 317~355 `_getForegroundColor`: P16 과 P256 모두 bold 이고 index < 8 이면 +8(bright). dim 은 전경 불투명도 `DIM_OPACITY`(`Constants.ts` 8, 0.5) → `Color.ts` 95~107 로 alpha `round(0.5 × 255)` = 128.
- 531~651: 밑줄 두께 `max(1, floor(fontSize × dpr / 15))` 장치 px, 색은 기본이면 전경(dim 포함), SGR 58 RGB 면 그 색, 인덱스면 bold 시 +8. 모양은 single/double(두 줄, 간격 = 두께 2배)/curly(칸마다 한 주기)/dotted(두께 길이 점선)/dashed(칸 폭의 floor(0.6)·floor(0.3)).
- 718~728: 취소선 두께 `max(1, floor(fontSize × dpr / 10))`, 전경색, 글자 높이 가운데.

native 에서 검사로 찾은 차이와 수정(`APP/src/terminal_surface.rs`):

| 항목 | 이전 native | 수정 |
| --- | --- | --- |
| `38;5;0~7` + bold | 밝게 하지 않음 | `Appearance::resolve`에서 Indexed < 8 도 +8 |
| inverse + bold/dim | 전경색을 먼저 bold/dim 처리한 뒤 교환(배경이 bright 로 칠해짐) | `paint`에서 색 지정을 먼저 교환하고 새 전경에만 bold/dim 적용 |
| dim | RGB × 0.66 | 전경 alpha 128(`DIM_ALPHA`), 셀 배경 위에 섞임 |
| 밑줄 | 모든 종류를 1pt 한 줄, 전경색, 셀 경계에 걸침 | `paint_underline`: 5종 모양, SGR 58 색, xterm 두께 공식, 셀 안쪽 아래 |
| 취소선 두께 | 1pt 고정 | xterm 두께 공식 |

검사는 COLUMNS 12 × ROWS 4 core 에 SGR 시퀀스를 넣고 pixels_per_point 2 로 `paint`를 불러 shape 를 단언합니다: 16색·bold bright·256색 bold bright·256 cube·truecolor 글자색, inverse 기본/지정색의 글자·배경 rect, inverse+bold 의 bright 글자와 bright 아닌 배경, dim alpha 128, hidden 의 글자 없음과 배경 유지, 밑줄 single 위치·두께 0.5pt·색, double 두 줄 간격 1pt, curly 9점 경로와 높이 1pt, dotted 0.5pt 조각들, dashed (0, 4.5)·(6.5, 1.5), SGR 58 RGB 색, SGR 58;5;2 + bold → ansi 10, dim 밑줄 alpha 128, 취소선 가운데 1pt, hidden+밑줄+취소선은 선 없음.

남은 범위: 실제 글꼴 픽셀은 실기. 밑줄 점선의 셀 경계 위상(`$variantOffset`)은 재현하지 않음, overline(SGR 53)은 vendored VT core 가 지원하지 않아 범위 밖. 굵은·기울임 글꼴은 실기 항목이 아니라 코드 사실입니다(7.2 절): native 는 bold·italic 셀도 같은 글꼴 face 로 그립니다.

### 2.2 terminal-agent-9 스크롤

원본: `node_modules/@xterm/xterm/src/browser/CoreBrowserTerminal.ts` 1021~1050. Shift+PageUp/Down(`Keyboard.ts` 33·34 → `PAGE_UP/DOWN`)은 `scrollLines(±(rows - 1))`. 조합 keydown(`CompositionHelper.keydown` false)과 사용자 입력(`CoreService.ts` 69, `scrollOnUserInput` 기본 true)은 바닥으로 이동합니다. Cmd+화살표처럼 key 가 없으면 이동하지 않습니다.

수정: `handle_input`의 PageUp/PageDown 이동량을 `rows - PAGE_OVERLAP_ROWS(1)`로, `input_event`의 비어 있지 않은 preedit 는 `view.offset = 0`(native 는 offset 0 에서만 preedit 를 그리므로 스크롤한 채 한글을 치면 조합이 보이지 않던 결함도 같이 해소).

검사: input_tests 의 실제 `/bin/cat` PTY Hub 세션에 60줄을 보내 history(≥ 46)를 만든 뒤 `handle_input`으로 Shift+PageUp 23 → 46, Shift+PageDown 23, Cmd+ArrowUp 유지, 글자 입력 0, 그리고 offset 10 에서 ArrowUp·Paste·Preedit 각각 0 을 단언합니다. history 상한 clamp 는 기존 `paint`(`view.offset.min(history)`)가 매 frame 하므로 같은 frame 에 여러 PageUp 이 오면 중간 값이 history 를 넘을 수 있으나 그리기 전 clamp 되어 결과는 같습니다.

### 2.3 terminal-agent-17 키 인코딩

원본: `node_modules/@xterm/xterm/src/common/input/Keyboard.ts` `evaluateKeyboardEvent`(isMac true, `macOptionIsMeta: true` = `terminal-view.tsx` 270), Shift+Enter 만 `terminal-view.tsx` 61~63·311~316 custom handler 가 `\n`.

oracle: `docs/utils/2026-12-03-xterm-keyboard-oracle.mjs`가 `Bun.build`(xterm 소스의 `common/…` 경로 해석 plugin)로 원본 `Keyboard.ts`를 묶어 직접 실행하고 `APP/tests/fixtures/xterm-keyboard-oracle.rs`를 씁니다. 특수키 26종(화살표·Home/End·Insert/Delete·PageUp/Down·Tab·Backspace·Enter·Escape·F1~F12) × modifier 10조합 × app cursor 2, 문자키 17종 × Ctrl/Alt/Cmd 포함 조합 = 656건. 수정자 없는 인쇄 문자는 native 에서 `Event::Text` 경로라 제외했습니다.

검사는 각 건을 egui `Event::Key`(physical_key 포함)로 만들어 실제 `input_event` → `encode_input`(app cursor 는 `Mode::APP_CURSOR`) 결과와 비교합니다(`Ignore`·`ClipboardShortcut`·Unhandled 는 원본의 key 없음과 같음).

실패 먼저: 수정 전 실행에서 20건 불일치(Ctrl+Space 무시, Ctrl+Shift+2/-(`@`·`_`) 무시, Ctrl+Alt+Shift 숫자·기호가 shift 전 문자, Ctrl+Alt+`-`가 egui 기호 `−`(U+2212), Ctrl+Alt+`'` 무시). 원인은 `key_input`의 Ctrl/Cmd 분기가 `symbol_or_name()` 한 글자만 쓴 것입니다. 수정: 그 분기에서 기존 `meta_character(key, shift)`(US 배열 shift 표)를 먼저 쓰고, 표에 없는 키만 기존 경로를 씁니다. 수정 뒤 656건 일치.

### 2.4 terminal-agent-20 IME 조합

원본: `node_modules/@xterm/xterm/src/browser/input/CompositionHelper.ts` 215~247(조합 중 composition view 를 커서 칸 `min(x, cols-1)`·`y`에 셀 높이로 놓고 textarea 를 같은 자리로 옮겨 IME 후보창 위치를 알림), `css/xterm.css` 79~87(`.composition-view` 배경 `#000`, 글자 `#FFF`, z-index 로 셀 위). TAIDE 는 `terminal-view.tsx` 11 에서 이 CSS 를 그대로 씁니다. 343~381 의 beforeinput/input 처리는 WKWebView 확정 문자 중복 회피용이고 native 는 egui `Ime::Commit`이 그 역할입니다.

수정: preedit 를 전경색으로 셀 위에 겹쳐 그리던 것을, 글자 폭 × 셀 높이의 검은 배경 rect 와 흰 글자로 커서 칸에 그립니다(`COMPOSITION_BACKGROUND`·`COMPOSITION_FOREGROUND`).

검사: "ab" 뒤 커서 칸(2,0)에 preedit "한글" 텍스트가 정확한 위치·흰색, 같은 폭의 검은 rect, `output.ime.cursor_rect` = 커서 칸, `rect` = 터미널 rect, 포커스가 없으면 preedit·ime 모두 없음. commit 의 PTY 도달·조합 중 키 억제·조합 취소는 기존 `terminal-host` 검사(`headless_surface의_measured_attach와_ime_확정은_실제_pty에_연결된다`, `terminal_editor의_ax_focus_왕복은_미확정_조합을_취소하고_pty입력을_보존한다`)와 `pending_input은_…`이 덮습니다. 실제 IME·OS 후보창 위치는 사용자 실기입니다.

### 2.5 terminal-agent-25 링크 열기 실패 toast

원본: `src/widgets/terminal-pane/terminal-session.tsx` 220~222(`openExternalUrl(uri).catch(() => toast.error(t('terminal.openLinkFailed')))`). 기능표 원본 열의 `terminal-session.tsx`는 이 경로입니다.

검사(실제 App): `launch_terminals_with`(기존 `launch_terminals`에 주입 플랫폼 인자를 더한 도우미, 기존 호출은 그대로)로 `open_url`이 URL 을 기록하고 실패를 돌려주는 `LinkPlatform`을 넣어 App 을 띄우고, 실제 PTY 터미널에 URL 을 출력시켜 그 글자를 Cmd+클릭합니다. 플랫폼에 그 URL 이 정확히 한 번 닿고 `Kind::Error` + `terminal.openLinkFailed` 문구 toast 가 정확히 하나 보이는지 단언합니다. 코드 변경 없음.

### 2.6 terminal-agent-42 스크롤백 바이트 예산

원본: `src/entities/terminal/scrollback-budget.ts`(줄 수 × `SCROLLBACK_BYTES_PER_LINE_ESTIMATE` 512, `src/shared/constants/terminal.ts` 39·42·45 의 2 MiB~32 MiB clamp). native 는 `APP/src/terminal_tabs.rs` `attach_inner`가 줄 수 × 512 를 `scrollback_bytes`로 넘기고 `crates/taide-runtime/src/terminal_actions.rs` 56 이 `resolve_scrollback_bytes`로 clamp 해 ring 을 만듭니다.

검사: 공용 fixture `native/taide-native-terminal/tests/fixtures/session.rs`에 `TAIDE_NATIVE_FIXTURE_REPLAY_FILL` 모드(준비 출력 전 64바이트 줄 3 MiB)를 추가하고, 실제 `Tabs::attach`로 설정 5000줄·1000줄 세션을 띄워 `services.terminal.attach`의 replay 바이트(preamble 제외)가 각각 (2,560,000 − 64, 2,560,000], (2 MiB − 64, 2 MiB] 인지 단언합니다(ring 은 줄 경계로 잘라 최대 한 줄 덜 보관). 상한 clamp 는 기존 `crates/taide-model/src/terminal.rs` 단위 검사가 덮습니다. 코드 변경 없음.

### 2.7 terminal-agent-49 터미널 설정의 셸 프로필

원본: `src/widgets/settings-view/settings-terminal-section.tsx` 60~74(셸 입력 아래, 조회 중 `settings.loading`, 아니면 `ShellProfileList`), `src/features/settings/shell-profile-list.tsx`(행마다 이름 `font-medium`·경로 `font-mono`, `aria-pressed = path === shellOverride`, 활성 행 강조·Check, 클릭 시 `shellOverride: path`).

검사(UI 하네스, `--features native-host,inspection`): 실제 `settings_view::Views`를 그리고 첫 frame 의 resource 요청 중 글꼴만 먼저 답해 셸 조회 중 `settings.loading` 수와 행 없음, 셸 응답 뒤 loading 이 하나 줄고 두 행이 위에서 아래로 그려지며 이름은 monospace 가 아닌 글꼴·경로는 monospace, override 와 같은 행만 accesskit `Toggled::True`, 둘째 행 클릭은 `Change::Code(CodeChange::Shell(path))` 하나, override 를 바꾸면 눌림이 옮겨감을 단언합니다. 글꼴·scrollback·커서·셸 override 의 실행 중 반영은 기존 App 검사(비고에 적힌 것)가 덮습니다. 코드 변경 없음. 실제 `/etc/shells` 목록과 행 픽셀은 사용자 실기입니다.

## 3. 원본과 다르게 둔 점(근거)

- dotted 밑줄의 셀 사이 위상 이어짐(`CellColorResolver.ts` `$variantOffset`)은 재현하지 않았습니다. 칸마다 점선이 새로 시작합니다(픽셀 수준, 실기 항목).
- curly 밑줄은 xterm 의 칸당 베지어 4개 대신 칸당 9점 사인 경로로 그립니다(같은 한 주기·같은 진폭).
- double 밑줄은 xterm 이 마지막 행에서만 위로 올리는(`restrictToCellHeight`) 것과 달리 항상 셀 안에 그립니다(clip 으로 잘리지 않게).
- 기존 `DIM_FACTOR`·`dim()`은 alacritty 의 Dim 계열 named color(`Appearance::indexed`) 해석에 그대로 남았습니다(VT core 가 셀에 그 색을 넣지 않아 도색 경로에서는 쓰이지 않음).

## 4. 검증 명령과 결과

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/audit-terminal`입니다.

| 명령 | 결과 |
| --- | --- |
| `bun docs/utils/2026-12-03-xterm-keyboard-oracle.mjs` | 종료 0, fixture 656건 생성(첫 시도의 런타임 plugin 방식은 bare 경로 해석 실패 → `Bun.build` 방식으로 바꿈) |
| app `cargo test --quiet --lib -- 셀_그리기는_xterm 조합중_preedit key_encoding은 shift_page와 --test-threads=2` (key_input 수정 전) | 3 passed, 1 failed(key_encoding 20건 불일치) |
| app `cargo test --quiet --lib -- key_encoding은 option_as terminal_surface:: --test-threads=2` (수정 뒤) | 49 passed |
| 변형 3건(Indexed bright 끔, `PAGE_OVERLAP_ROWS` 0, composition 배경 제거)으로 같은 세 검사 | 3 failed(의도), 변형 되돌림 |
| app `cargo test --quiet --lib -- 실제_app_터미널_링크_열기_실패는 --test-threads=2` | 1 passed. 변형(`result.is_err()` → `is_ok()`)에서 `phase=link failure toast`로 failed, 되돌림 |
| app `cargo test --quiet --test terminal-host -- native_attach는_설정_scrollback --test-threads=2` | 첫 실행은 검사 작성 오류(세션 한도 1)로 실패 → `Limits.sessions` 2 로 고친 뒤 1 passed(2.6s). 변형(`REPLAY_BYTES_PER_LINE` 256)에서 `lines=5000 replay=2097116`로 failed, 되돌림 |
| UI `cargo test --quiet --features native-host,inspection --test settings-shell-profiles -- --test-threads=2` | 1 passed. 변형(active 비교 반전)에서 failed, 되돌림 |
| `cargo fmt -- --check`(app, UI, taide-native-terminal) | app·UI 는 내 변경만 차이 → `cargo fmt` 적용 뒤 바뀐 파일이 내 파일뿐임을 git status 로 확인. terminal crate 통과 |
| app `cargo check --quiet --all-targets` | 종료 0, 내 파일 경고 없음(남은 경고는 기존 vendor·`editor-code-actions`·`zen`·`inlay-hints`) |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 종료 0, 기존 `tests/workbench.rs` 경고만 |
| taide-native-terminal `cargo check --quiet --all-targets` | 종료 0 |
| app `cargo test --quiet --lib -- terminal_ string_audit toast settings_consumers --test-threads=2` + 휴지통 검사 3개 `--skip` | 110 passed |
| app `cargo test --quiet --test terminal-host -- --test-threads=2` | 57 passed |
| taide-native-terminal `cargo test --quiet -- --test-threads=2` | 40 passed |

- 변형 확인은 lane 지시에 따라 임시 편집 후 되돌렸고, `terminal_agent.rs`·`terminal_tabs.rs`·`settings-code-view.rs`는 되돌린 뒤 git diff 가 비어 있음을 확인했습니다. `terminal_surface.rs` 변형은 되돌린 뒤 위 110건 실행에 같은 검사가 포함되어 통과했습니다.
- UI `src`와 `taide-model`은 바꾸지 않아(UI 는 새 통합 검사 파일만) remote-web wasm 확인은 실행하지 않았습니다.
- 사용자 문구를 추가하지 않았습니다(`string_audit` 포함 110건 통과).
- 필터 없는 앱 전체 검사와 UI `snippet_` 검사는 실행하지 않았습니다(메인 병합 게이트).

## 5. 남은 범위(사용자 실기)

- 3: 실제 글꼴로 본 밑줄·취소선 픽셀, dim 의 체감 밝기(굵은·기울임 글꼴 미렌더는 실기가 아니라 코드 사실로 7.2 절에서 추적).
- 9: 트랙패드 관성 체감.
- 20: 실제 한글·일본어 IME 조합 표시와 OS 후보창 위치.
- 49: 실제 `/etc/shells` 기반 목록 모양.

## 6. 바꾼 파일

- 코드: `APP/src/terminal_surface.rs`(`Appearance::resolve`, `paint`, 새 `paint_underline`, `key_input`, `handle_input`, `input_event`, 상수, 검사 3개), `APP/src/terminal-input-tests.rs`(검사 1개), `APP/src/application-terminal-agent-tests.rs`(`launch_terminals_with`, `LinkPlatform`, 검사 1개), `APP/tests/terminal-host.rs`(검사 1개), `native/taide-native-terminal/tests/fixtures/session.rs`(REPLAY_FILL 모드), `UI/tests/settings-shell-profiles.rs`(새 파일), `APP/tests/fixtures/xterm-keyboard-oracle.rs`(생성물).
- 문서: 이 QA, `docs/utils/2026-12-03-xterm-keyboard-oracle.mjs`, 기능표 일곱 행, 영역 문서 `13-remaining-terminal-agent.md` 1.2 절 아래 갱신 한 줄.
- 문서와 코드 차이: 영역 문서 13 에는 이 일곱 행의 절이 없어(2026-11-04 기준 complete) 1.2 표 아래 갱신 한 줄로 적었습니다.

## 7. 수정(audit-terminal lane 리뷰 반영, 2026-12-03)

이 묶음 일곱 행에는 리뷰 차단 항목이 없었습니다(차단 1건은 terminal-agent-10, wiring QA 7절). 비차단 지적 세 건을 아래처럼 처리했습니다.

### 7.1 terminal-agent-17: shift 된 논리 키

지적: egui-winit 은 Shift+; 를 `Key::Colon`처럼 이미 shift 된 논리 키로 보낼 수 있는데 oracle 656건은 `Key::Semicolon`+shift 모양만 덮는다.

확인: egui(`native/vendor/egui-input/src/data/key.rs` 513~543)에서 shift 된 논리 키는 `Colon`·`Plus`·`Pipe`·`Questionmark`·`Exclamationmark`·`OpenCurlyBracket`·`CloseCurlyBracket`이고 모두 ASCII 기호입니다. 그런 키는 `key_input`에서 `meta_character`가 None 이어도 `symbol_or_name` 한 글자로 같은 문자가 되고, Alt 경로(`input_event`)는 physical key 로 `meta_character`를 다시 찾습니다. 그래서 결과는 같아야 하지만 검사로 고정되어 있지 않았습니다.

검사 확장: `key_encoding은_xterm_6_keyboard의_…`가 oracle 의 shift 건 가운데 기준 키가 `OpenBracket`·`Backslash`·`CloseBracket`·`Slash`·`Semicolon`인 20건(키 5 × shift 조합 4)을 shift 된 논리 키 + 원래 physical key 로 한 번 더 실행해 같은 oracle 값을 단언합니다(`Num1`·`Equals`는 oracle 17종에 없어 범위 밖). 실행 건수(20)도 단언합니다. 코드 변경 없음.

- 변형 확인: Alt 경로의 physical key 대체를 없애면(`physical_key.and(None)`) 새 5건(`OpenBracket OpenCurlyBracket shift=true alt=true …: None != Some(Write([27, 123]))` 등)으로 실패하고, 되돌린 뒤 통과했습니다.
- 실제 OS 이벤트 모양(어떤 배열·IME 상태에서 winit 이 어떤 논리 키를 주는지)은 사용자 실기입니다.

### 7.2 terminal-agent-3: 굵은·기울임 글꼴은 코드 사실

지적이 맞습니다. 처음 QA 는 이를 "사용자 실기"로 분류했으나, `terminal_surface.rs` `paint`는 bold·italic 셀도 `appearance.font`(같은 face)로 글자를 그리고 `CellFlags::BOLD`는 색(bright)과 밑줄 색에만 씁니다(5140~5160 부근). 원본 xterm 은 `fontWeightBold`(기본 bold)와 italic 글꼴로 그립니다. 행 3 의 원본 문구(16/256/truecolor, inverse, dim, hidden, 밑줄, 취소선, wide char)에는 없어 complete 를 막지 않지만, 잊히지 않도록 이 절과 기능표 행 3 비고에 코드 사실로 적고 unresolved 로 메인에 넘깁니다(새 행 추가는 문서 근거가 있어야 하므로 이 lane 에서 만들지 않음).

### 7.3 UI `tests/settings-shell-profiles.rs`의 feature 요구

지적: `Output.traces`는 `#[cfg(any(test, feature = "inspection"))]`라 통합 검사에 `inspection`이 필요한데 `Cargo.toml`에 `[[test]] required-features`가 없어 기본 feature 의 `cargo check --all-targets`에서 이 대상이 컴파일되지 않는다. 확인 결과 기존 `editor-*.rs` 등도 같은 상태이고 병합 게이트는 항상 `--features native-host,inspection`입니다. `Cargo.toml` 변경은 이 lane 에서 금지(허락 항목)라 바꾸지 않았고, 기존 검사와 같은 관례를 따른 것으로 둡니다.

### 7.4 검증

모든 cargo 명령은 app manifest, `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/audit-terminal`입니다.

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --lib -- terminal_surface:: terminal_scrollbar:: terminal_ruler:: terminal_input 실제_app_닫힌_프로젝트의_대기_diff는 --test-threads=2` | 53 passed(확장한 key_encoding 포함) |
| 변형(Alt physical 대체 제거)으로 `-- key_encoding은` | 1 failed(의도, 새 5건), 되돌림 |
| `cargo test --quiet --lib -- key_encoding은 scrollbar terminal_ruler:: --test-threads=2`(되돌린 뒤) | 8 passed |
| `cargo fmt -- --check`, `cargo check --quiet --all-targets` | 통과, 종료 0(기존 경고만) |

- 바꾼 파일: `native/taide-native-app/src/terminal_surface.rs`(keyboard oracle 검사 확장), 기능표 terminal-agent-3·17 비고, 이 QA.
