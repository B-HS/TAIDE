# fix-desktop-34 display: 터미널 크기 변경과 이모지 표시

> 작성일: 2026-12-23 · lane `fix-desktop-34` 2/2 · 원본: `old-taide`(v0.3.0)와 `@xterm/xterm` 6.0.0
> 경로 약어 `TERM` = `native/taide-native-terminal`, `APP` = `native/taide-native-app/src`.
> 캡처와 시나리오: `TAIDE-lanes/parity/lanes/fix-desktop-34/{shots,scenarios}`(저장소 밖).

## 1. id별 판정

| id | 판정 | 고친 곳 | 검사 |
| --- | --- | --- | --- |
| terminal-5 | fixed | 새 파일 `TERM/emulator/src/reflow.rs`, `lib.rs` `resize_terminal` | `TERM/tests/resize.rs` 5건, 실제 App `display_tests::실제_app_터미널_폭을_여러_번_바꿔도_zsh_프롬프트는_하나이고_앞선_출력이_남는다` |
| terminal-6 | fixed | 새 파일 `APP/emoji-glyphs.rs`·`emoji-system.rs`, `terminal_fonts.rs` `prepare_shown`, `application.rs` plugin 등록 한 줄 | `emoji_glyphs::tests` 6건, 실제 App `display_tests::실제_app_터미널의_이모지는_네모가_아니라_자기_칸에_컬러_그림으로_나온다` |
| seen-1 터미널을 세로로 늘리면 커서 아래가 비어 있어도 되돌려 보기의 줄이 화면으로 내려옴 | fixed | `reflow.rs` `resize_rows` | `resize.rs` 기준 화면 `cleared-screen-with-scrollback` |
| seen-2 편집기·미리보기·탐색기·팔레트의 이모지도 같은 네모 | fixed | terminal-6과 같은 코드 | `emoji_glyphs::tests`(UI 글꼴 경우), 드라이버(5절) |

실제 앱 경로: 크기는 `terminal_surface` 측정 → `Session::resize` → `SharedTerminal::resize_with_delivery` → `TerminalCore::resize_outcome` → `reflow::resize`. 이모지는 `NativeApplication::new`의 `terminal_fonts::load`와 `add_plugin(Sprites)`를 지나 모든 프레임의 글에 적용됩니다.

## 2. terminal-5: 정한 규칙

vendor의 grid는 고치지 않았습니다. `Term::resize` 앞뒤에서 처리합니다. 원본 근거는 xterm `Buffer.ts` `resize`·`_reflowLarger`·`_reflowSmaller`, `BufferReflow.ts`, `OptionsService.ts` 48행입니다.

1. **커서가 있는 줄은 접지 않습니다.** 폭을 바꾸기 전에 그 줄(이어진 행 모두)을 grid에서 꺼내 빈 행으로 바꾸고, 바꾼 뒤 제자리에 폭만 자르거나 채워 되돌립니다. 셸이 예전 폭으로 계산한 자리에 프롬프트를 다시 그리므로 조각이 남지 않습니다.
2. **되돌려 보기가 비어 있으면 아래쪽 빈 행부터 씁니다.** 접혀서 늘어난 행이 위로 밀린 만큼 아래 빈 행을 버리고 도로 내립니다.
3. **세로로 늘릴 때** 커서가 맨 아래 행이면 되돌려 보기를 내리고, 아니면 아래에 빈 행을 더합니다(seen-1).

기준 화면은 `docs/utils/2026-12-23-xterm-resize-oracle.mjs`가 실제 `xterm.mjs`를 돌려 만든 `TERM/tests/fixtures/xterm-resize.txt`입니다. 13가지 경우의 모든 단계에서 화면 글, 줄 이어짐, 되돌려 보기 줄 수, 커서 자리가 같습니다. zsh 프롬프트 경우는 점검이 기록한 PTY 출력과 같은 바이트입니다.

## 3. terminal-6: 그리는 방법

- **원인**: epaint 0.36.2는 윤곽선 글꼴만 그려 Apple Color Emoji를 쓸 수 없고, egui에 든 흑백 이모지 글꼴에는 새 이모지가 없습니다. 편집기, 마크다운 미리보기, 탐색기 이름도 같은 네모였습니다(고치기 전 캡처 `before-editor-source`, `before-editor-preview`).
- **자리**: 이모지마다 폭만 있고 그림이 없는 작은 글꼴을 메모리에서 만들어(`blank_font`, 약 16KB) 모든 글꼴 목록에서 이름을 지정한 글꼴 뒤, egui 기본 글꼴 앞에 넣습니다. 그래서 줄 폭, 커서, 선택이 이모지 폭과 맞습니다.
- **그림**: egui plugin(`Sprites`)이 프레임 끝에서 그 빈자리를 찾아 CoreText로 그린 그림을 얹습니다. 그림은 글자·크기별로 한 번만 만들고, 512개를 넘으면 최근 16프레임에 보이지 않은 것만 버립니다(9절). 새 의존성과 글꼴 파일은 없습니다. CoreText·CoreFoundation 함수 네 개는 이미 쓰는 framework에 직접 선언했습니다(`Cargo.toml`의 기능 목록을 바꾸지 않기 위해서입니다).
- **대상 글자**: macOS 27.2의 CoreText가 컬러 이모지로 고르는 글자 1,310개를 93개 범위로 고정했습니다. `⚠`, `⏺`, `▶`처럼 기본이 글자 모양인 것은 그대로 두고, 뒤에 이모지 모양 선택자(U+FE0F)가 붙으면 컬러로 바꾸며 흑백 글자는 숨깁니다. Menlo에 있는 `⚡`는 터미널과 편집기에서 흑백으로 남습니다.
- **크기**: 터미널은 원본 canvas처럼 기기 픽셀 크기로, 나머지는 웹 페이지처럼 글꼴 크기로 그린 뒤 배율을 곱합니다. 이 글꼴은 작은 크기에서 폭이 넓어져(13pt에서 1.31배, 26pt에서 1.0배) 둘이 다릅니다.

앞서 받아들인 "컬러 이모지는 egui 한계"(`docs/acknowledge/2026-10-06-native-transition-decisions.md` 61행)는 이번 메인 결정으로 해소됐습니다.

## 4. 원본과 다르게 둔 점

| 자리 | 원본 | native | 이유 |
| --- | --- | --- | --- |
| 폭을 줄일 때 커서 아래에 글이 있음 | 맨 아래 줄의 글을 지우거나 커서가 다른 줄로 감 | 빈 행만 쓰고 글은 남기며 커서는 자기 줄에 둠 | 원본의 데이터 손실 |
| 되돌려 보기 0줄 | 줄을 접지 않고 자름 | 접고, 아래 빈 행을 쓰고 넘치는 줄만 버림 | 글이 덜 사라짐 |
| 편집기·UI의 묶음 이모지(가족, 직업 등) | 한 그림 | 사람마다 나눠 보임 | 메인 결정이 허용. 터미널은 원본도 칸마다 나눠 그림 |
| 편집기·UI의 `❤️`·`1️⃣` 바로 뒤에 글자가 붙음 | 원래 크기 | 다음 글자와 겹치지 않게 작게 | epaint가 준 폭이 흑백 글자 폭 |
| 큰 제목 안의 이모지 | 글꼴 크기만큼의 폭 | 좌우에 여백이 조금 더 있음 | 빈 글꼴의 폭 비율이 하나 |
| 터미널의 국기 글자 하나 | 이웃 칸과 겹침 | 한 칸에 맞춰 줄임 | 읽을 수 있게 함 |

## 5. 드라이버 확인

| 시나리오 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| `display-resize`(점검 t22: 분할 뒤 경계를 세 번 끌기) | 세 번 끈 뒤 프롬프트 조각이 남고 `first line`·`right`가 사라짐(`before-resize-3`) | 끌 때마다 찍은 세 화면 모두 두 줄과 프롬프트 하나. 왼쪽 칸의 실제 powerline 프롬프트도 조각 없음 |
| `display-emoji`(점검 t61) | 26개 가운데 24개와 `🏗`가 네모(`before-emoji`) | 모두 컬러 |
| `display-editor`(편집기와 마크다운 미리보기) | 네모와 흑백이 섞임 | 모두 컬러, 한글과 baseline이 맞음 |
| `display-ui`(편집기 선택, 탐색기와 파일 찾기의 이모지 이름) | 따로 찍지 않음 | 선택 영역과 글자 자리가 맞고 이름이 컬러로 보임 |
| `core-lines`(앞 묶음) | - | 정상 종료 |

## 6. 실패 → 통과 기록과 놓쳤던 이유

- `cargo test … --test resize`: 고치기 전 코드에서 13가지 가운데 10가지가 실패(프롬프트 조각, 되돌려 보기로 밀림, 커서 자리) → 고친 뒤 통과. 나머지 네 검사(여러 번 바꾸기, 되돌려 보기 0줄, 커서 아래 글, 무작위 4,000번)와 실제 App 크기 검사는 고친 뒤에 써서 실패 기록이 없습니다.
- 이모지 검사는 구현 뒤에 써서 실패 기록이 없습니다. 고치기 전 상태는 드라이버 캡처로만 남겼습니다.
- 놓친 이유: 크기 검사는 줄 수와 선택 좌표만 보고 셸이 다시 그리는 출력을 넣지 않았습니다. 글꼴 검사는 어느 글꼴을 고르는지만 보고 글자가 실제로 그려지는지 보지 않았습니다.
- 바꾼 기존 기대값은 없습니다.

## 7. 실행한 검증(모두 종료 코드 0)

- `TERM` workspace 전체 `cargo test` 195건
- UI `cargo check --all-targets --features native-host,inspection`, UI 전체 `cargo test` 1,431건(필터 없음)
- 앱 `cargo check --all-targets`(기본, `--features inspection`)
- 앱 lib `terminal font pty emoji display_tests string_audit` 필터 146건(휴지통 검사 3개 제외), 앱 통합 검사 `terminal-*` 7개 파일 83건
- clippy `-D warnings`: `TERM` workspace, 앱 lib·tests. `cargo fmt -- --check`: `TERM`, emulator, 앱, UI
- 필터 없는 앱 전체 검사는 메인의 병합 게이트 몫이라 실행하지 않았습니다.

## 8. 남은 것

사용자 실기: 실제 프롬프트로 창과 분할 경계를 빠르게 끌기, 실제 모니터에서 이모지 색과 크기.

- [ ] 목록은 macOS 27.2 기준입니다. 뒤에 추가되는 이모지는 네모로 나오고, 오래된 macOS에 없는 이모지는 빈칸으로 나옵니다. 필요한 때: 새 macOS가 이모지를 더하거나 지원 macOS를 정할 때 목록을 다시 만듭니다.
- [x] 폭을 바꾸는 데 걸리는 시간: 10,000줄 2.0ms, 상한까지 찬 100,000줄 설정 9.9ms(core QA 10절).
- [ ] 터미널의 흐린 글자(SGR 2) 속성은 이모지에 적용하지 않습니다. 원본 WebKit이 흐리게 그리는지 확인하지 못했습니다.
- [ ] macOS가 아닌 곳에서는 이모지가 전과 같습니다.

묶음 지시 밖에서 고친 파일: `APP/lib.rs`(모듈 선언), `APP/application.rs`(plugin 등록 한 줄), `APP/application-terminal-agent-tests.rs`(검사 파일 선언). `terminal_surface.rs`는 이 묶음에서 고치지 않았습니다.

## 9. 리뷰 반영(2026-12-24)

- **그림 보관**: 512종을 넘으면 통째로 비우던 것을 고쳤습니다. 한 화면에 512종 넘게 보이면 다시 그릴 때마다 전부 새로 만들었습니다. 새 검사 `한_화면에_보관_개수보다_많은_이모지가_보여도_…`는 고치기 전 코드에서 실패했습니다(다시 그린 한 번에 876개 생성, 1,024개 해제).
- **바꾼 기존 검사**: `같은_이모지는_…_비운다`는 이름을 `…_안_보이는_것을_비운다`로 바꾸고 입력을 513종에서 1,024종으로 늘렸습니다. 최근 16프레임의 그림을 남기게 되어 513종만으로는 512개를 넘게 해제하지 않기 때문입니다. 단언은 그대로입니다.
- **주석**: `emoji-glyphs.rs` 비공개 항목 5곳의 `///`를 지웠습니다. 같은 설명은 3절에 있습니다.
- **크기 변경 때 줄이 사라지던 결함**: core QA 10절에 있습니다. 고친 뒤 `display-resize`와 `display-emoji`를 다시 찍었고 화면은 5절과 같습니다.
- **남은 확인**: 편집기·UI에서 `❤️`·`1️⃣` 바로 뒤에 글자가 붙으면 그림이 원래 크기의 절반 이하로 작아집니다(4절). 메인이 허용한 차이는 묶음 이모지 분리뿐이므로 받아들일지 결정이 필요합니다.
- 검증 결과는 core QA 10절과 같습니다.
