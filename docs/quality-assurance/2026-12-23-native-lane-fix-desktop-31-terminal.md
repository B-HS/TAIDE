# fix-desktop-31 terminal: 터미널 본문을 원본과 맞춤

> 작성일: 2026-12-23 · lane `fix-desktop-31` 1/2 · 원본: `old-taide`(v0.3.0)와 `@xterm/xterm` 6.0.0, `@xterm/addon-webgl` 0.19.0
> 경로 약어 `APP` = `native/taide-native-app/src`, `WEBGL` = `node_modules/@xterm/addon-webgl/src`.
> 캡처와 비교 그림: `TAIDE-lanes/parity/lanes/fix-desktop-31/{shots,compare}`(저장소 밖). `before-*`가 고치기 전입니다.

## 1. id별 판정

| id | 판정 | 고친 곳 | 검사 |
| --- | --- | --- | --- |
| s2-terminal-drag-selection | fixed | `APP/terminal_surface.rs` `Mouse` 기본값, `take_mouse` | 실제 App `terminal_agent_tests` 4개(버그 문서) |
| terminalPreview-6 | fixed(검사의 실패 기록 없음, 10절) | `APP/terminal-glyphs.rs`(새 파일), `terminal_surface.rs` `paint` | `terminal_glyphs::tests` 7개, `paint_tests::상자_글자는_글꼴_대신_…`, `상자_글자로_가득한_화면은_…` |
| terminalPreview-13 | fixed | `paint`, `mixed_with_selection` | `paint_tests::선택한_칸은_…`, `선택한_상자_글자는_…` |
| terminalPreview-14 | fixed | `paint` | `paint_tests::osc8_링크_글자는_…` |
| terminalPreview-22 | fixed(링크 밑줄 단언은 실패 기록 없음, 10절) | `paint`, `show_external_link` | `paint_tests::막대와_밑줄_커서는_…`, 실제 App `실제_app_터미널_링크_열기_실패는_…`의 밑줄 단언 |
| terminalPreview-23 | fixed | `View::has_cursor` | `paint_tests::커서는_xterm처럼_처음_포커스하거나_…` |
| terminalPreview-24 | fixed | `paint_waiting` | `input_tests::셸이_붙기_전의_터미널은_…` |
| terminalPreview-25 | fixed(배율 2는 원본 실측 없음, 6절) | `cell_size` | `input_tests::칸_크기는_xterm처럼_…` |
| seen-1 글자의 세로 자리가 1px 위 | fixed | `cell_baseline`, `paint_cell_text` | `paint_tests::글자의_baseline은_…` |
| seen-2 조합 중인 한글이 확정된 글자보다 2px 위 | fixed | `paint`의 preedit | 같은 검사 |
| seen-3 넓은 글자 위의 커서가 반만 덮음 | fixed | `paint` | `paint_tests::막대와_밑줄_커서는_…` |
| seen-4 종료·실패 문구가 줄 상자 위로 붙음 | fixed(실패 기록 없음, 10절) | `status`가 `line_text::Label` 사용 | `terminal_실패와_종료_화면은_…`에 `line_box_findings` 추가 |

실제 앱 경로: `main.rs` → `NativeApplication` → `show_terminal_tab` → `Views::show_staged` → `paint`. 4절의 캡처는 실제 앱의 `eframe::App`으로 찍었습니다.

## 2. 원본 근거와 정한 규칙

- **끌기 선택**: 원인과 해결은 `docs/bug/2026-12-23-native-terminal-drag-selection.md`.
- **상자·블록·powerline 글자**: `WEBGL/CustomGlyphs.ts`의 목록 그대로 U+2500-257F 128개, 블록 60개(U+2580-259F와 U+1FB70-1FB97 가운데 원본이 정의한 것), 음영 3개, powerline 19개(U+E0A0-E0A2, U+E0B0-E0BF)입니다. 목록에 없는 글자(U+E0C0 등)와 결합 문자가 붙은 칸은 글꼴로 그립니다.
    - 글자마다 칸 크기의 texture를 한 번 만들고 칸마다 사각형 하나를 더합니다. 칸 크기, 배율, 글꼴 크기가 다르면 시트를 따로 두고 최근 4개만 남깁니다. 도형은 이미 의존하는 `resvg`의 `tiny_skia`로 채웁니다.
    - 선의 가운데는 선의 두 변이 물리 픽셀에 놓이게 맞춥니다. 배율 1에서는 원본의 반올림(`translateArgs`)과 식이 같습니다.
    - `╱ ╲ ╳`는 원본처럼 칸 밖으로 선 굵기만큼 넘쳐 모서리에서 가늘어지지 않습니다.
- **선택색**: `WEBGL/CellColorResolver.ts` 83-160. 배경색이 있거나 반전된 칸은 원래 배경에 선택색을 128/255만큼 섞습니다. 상자·블록·powerline 글자는 글자색에도 같은 비율로 섞고, 배경이 기본값인 반전 칸에서는 선택색이 됩니다. 선택된 칸의 흐린 글자(SGR 2)는 원래 농도로 그립니다.
- **OSC 8**: `AttributeData.ts` 152-156. 링크가 있으면 다른 밑줄이 있어도 점선입니다.
- **커서**: `WEBGL/RectangleRenderer.ts` 256-300. 막대는 왼쪽 안쪽 1px, 밑줄은 아래 안쪽 1px, 밑줄·빈 사각형·블록의 폭은 글자의 칸 수입니다.
- **링크 hover 밑줄**: `WEBGL/renderLayer/BaseRenderLayer.ts` 131-136. 두께 1pt이고 칸 아래에서 물리 픽셀 1개를 띄웁니다.
- **커서가 처음 보이는 때**: `CoreBrowserTerminal.ts` 274(포커스), `InputHandler.ts` 1965·2196(`?47`·`?1047`·`?1049`). native는 포커스했거나 코어의 버퍼 epoch가 0이 아니면 켭니다.
- **칸 크기**: `WEBGL/WebglRenderer.ts` 566-583. 폭은 `W`의 폭을 물리 픽셀로 내리고(배율 2 미만에서는 반올림) 높이는 올립니다.
    - 배율 1은 내림 대신 반올림합니다. 원본 WebKit은 배율 1에서 글자 폭 자체를 정수로 만들고(13px에서 8.0) 그 값을 내리므로 8입니다. native의 7.83을 그대로 내리면 7이 되어 원본과 8분의 1이 어긋납니다. 글자 모양은 바꾸지 않습니다.
- **글자의 세로 자리**: `WEBGL/TextureAtlas.ts` 504·696과 `Constants.ts` 12. 원본은 칸 높이에서 `ideographic` baseline(글꼴 descent를 정수로 반올림)만큼 올려 그립니다. native는 글꼴 ascent를 위에서부터 재서 배율 1에서 1px 위였고, 대체 글꼴의 한글은 자기 높이의 가운데에 놓였습니다. 이제 어느 글꼴이든 같은 baseline에 놓입니다.
- **조합 중인 글자**: `CompositionHelper.ts`의 `lineHeight = 칸 높이`인 DOM 글이라 `line_text::paint`로 그립니다.

## 3. 원본과 다르게 둔 점

| 자리 | 원본 | native | 이유 |
| --- | --- | --- | --- |
| 배율 2의 상자 선과 블록의 안쪽 변 | 반 픽셀에 걸쳐 가장자리가 번짐 | 물리 픽셀에 맞춤 | 메인 채택 결정 |
| 가는 선과 굵은 선이 만나는 모서리(`┍ ┎` 등) | 모서리에 1px 안팎의 빈틈 | 채움 | 선을 이루는 획의 끝이 겹치지 않아 생긴 틈이라 재현하지 않음 |
| 배율 1의 점선 끝, `╵ ╴` 등 반쪽 선의 끝 | 반 픽셀 번짐 | 정수 픽셀 | 메인 채택 결정 |
| 블록 커서 안의 글자색 | 테마와 무관한 검은색(`ThemeService.ts` 26) | 테마 배경색(그대로 둠) | 어두운 커서를 쓰는 밝은 테마에서 원본은 글자를 읽을 수 없음 |

`┊ ┋`는 원본 정의가 점 4개가 아니라 3개로 그리는데(`CustomGlyphs.ts` `FOUR_DASHES_VERTICAL`) 모양의 차이라 원본을 따랐습니다.

## 4. 캡처 측정

원본 `55-terminal`과 배율 1로 비교했습니다. `compare.py --spans`의 값입니다.

| 자리(상자) | 원본 | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| 프롬프트 배경의 아래(600,70,640,90) rows | [70,81] | [70,80] | [70,81] |
| `main`(856,66,890,81) columns | [857,865] [866,872] [874,880] [882,888] | [856,890](앞 글자가 밀려 들어와 겹침) | [857,865] [866,872] [874,881] [882,888] |
| `main` rows | [67,70] [71,78] | [67,68] [69,77] [80,81] | [68,69] [71,78] |
| 사용자 이름(297,66,488,81) rows, ink | [68,81], 435.5 | [66,81], 536 | [67,81], 478.2 |
| 마지막 화살표(916,60,935,90) rows, ink | [64,81], 154.2 | 그 자리에 없음(왼쪽으로 밀림) | [64,81], 154.2 |
| 오른쪽 눈금선의 끝(1380,860,1392,872) rows | [860,865] | [860,867] | [860,865] |
| 프롬프트 줄 전체(296,62,935,86)에서 다른 화소 | 0 | 3,954 | 780 |

- 남은 780화소는 글자 가장자리입니다. 글자 윗변이 원본보다 1px 위인 것(`h`의 rows가 원본 [68,78], native [67,78])은 baseline이 같고 글꼴 hinting이 달라 생긴 차이입니다.
- 셸의 `stty size`: 배율 1에서 53행 139열 → 50행 136열. 원본 캡처의 눈금선 길이(800px = 16px x 50행)와 프롬프트의 칸 자리(8px)가 같은 값입니다. 배율 2에서는 53행 139열 → 52행 145열(칸 7.5 x 15.5)입니다.
- `t1-box`·`t2-box`(xterm의 상자 정렬 시험 글, 에이전트 입력 상자, 진행 막대, powerline 줄): 고치기 전에는 세로선이 줄마다 끊기고 블록 사이에 옅은 줄이 있었으며 powerline 12자가 빈 네모였습니다. 고친 뒤 두 배율 모두 이음새가 없고 빈 네모가 없습니다.
- `t2-drag`: 드라이버로 누른 채 끈 화면입니다. 고치기 전에는 선택이 없고, 고친 뒤 끈 범위가 선택되며 배경색이 있는 프롬프트는 색이 섞입니다.

### 그리기 시간

200열 60행, 배율 2, 디버그 빌드, 데워진 뒤 40프레임 평균입니다. 재는 검사는 잰 뒤 지웠습니다.

| 화면 | `paint` 전 | 후 | tessellate 전 | 후 |
| --- | ---: | ---: | ---: | ---: |
| 전부 상자 글자(8종) | 14.9ms | 6.8ms | 10.1ms | 8.3ms |
| 전부 영문자 | 14.6ms | 14.7ms | 10.1ms | 10.9ms |

영문자 화면은 도형의 수와 종류가 전과 같으므로 tessellate 차이는 측정의 흔들림으로 봅니다.

## 5. 실패에서 통과까지

- 고치기 전에 실행해 실패를 본 검사: 실제 App 끌기 3개, `paint_tests` 8개, `input_tests` 2개, 조합 중 글자의 baseline 단언(11 대 13).
- 실패를 확인하지 못한 검사: `terminal_glyphs::tests` 7개는 새 모듈과 함께 썼습니다. 링크 hover 밑줄 단언과 `line_box_findings` 단언은 고친 뒤에 더했습니다. 두 터미널 끌기 검사는 고치기 전에도 통과했습니다(이유는 버그 문서).
- 바꾼 기존 기대값은 없습니다.
- `terminal_glyphs::tests::상자_글자_128개는_…`은 원본 정의를 `docs/utils/2026-12-23-native-terminal-glyph-oracle.mjs`로 뽑은 `tests/fixtures/terminal-glyphs.json`을 원본 순서대로 그려 칸 크기 4종에서 화소마다 비교합니다. 선이 만나는 가운데 부분, 점선 끝의 반 픽셀, 대각선의 표본 오차(32/255)는 비교에서 뺍니다.

## 6. 사용자 실기

- [ ] 터미널에서 글자를 끌어 선택하고 복사하기, 가장자리 밖으로 끌어 스크롤하며 선택하기, 두 터미널을 나눠 각각 끌기
- [ ] Retina 화면에서 같은 크기의 창에 원본과 native를 띄우고 `stty size` 비교. 배율 2의 원본 캡처가 없어 원본 WebKit이 배율 2에서 글자 폭을 소수로 재는지 확인하지 못했습니다. 소수로 재면 두 앱이 같고, 정수로 재면 원본의 칸이 8px이라 native의 열이 더 많습니다
- [ ] 에이전트 CLI의 입력 상자, 진행 막대, tmux 테두리가 끊기지 않는지
- [ ] 한글을 입력할 때 조합이 끝나는 순간 글자가 위아래로 움직이지 않는지
- [ ] 터미널 두 개를 나눠 둔 채 앱을 다시 켰을 때 포커스하지 않은 쪽에 커서가 없는지

## 7. 테스트 부채

- 배율이 다른 모니터 사이로 창을 옮길 때의 상자 글자: 칸 크기로 시트를 고르므로 새로 만들어야 하지만 실제 이동은 검사하지 않았습니다. 창을 옮긴 뒤 선이 번지면 확인합니다.
- 칸 폭이 5px 미만인 글꼴(6pt, 배율 1): 굵은 선이 칸을 거의 채워 방향을 구분하기 어렵습니다. 원본도 같습니다.
- 끄는 도중 mouse 보고 모드가 켜지면 원본은 선택을 지우고(`SelectionService.disable`) native는 남깁니다. 이번 지시(지금처럼 끌기만 끝남)대로 두었습니다.

## 8. 검증

target은 `TAIDE-lanes/targets/fix-desktop-31`, 모두 `--locked --offline`입니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 종료 0 |
| UI `cargo test --features native-host,inspection`(필터 없음) | 1,329개 통과, 실패 0 |
| UI `cargo clippy --all-targets --features native-host,inspection -- -D warnings` | 종료 0 |
| 앱 `cargo check --quiet --all-targets`, `--features inspection` | 종료 0 |
| 앱 `cargo clippy --all-targets -- -D warnings`, `--features inspection` | 종료 0 |
| 앱 lib `터미널 terminal agent pane zen error_boundary` `--test-threads=2` | 240개 통과 |
| 앱 통합 `terminal-host` `terminal-links` `terminal-file-links` `terminal-dispatch` `terminal-frames` | 78개 통과 |
| 앱 lib `string_audit` | 2개 통과 |
| UI·앱 `cargo fmt -- --check` | 종료 0 |

`native/taide-native-terminal`과 UI crate는 고치지 않았습니다. 필터 없는 앱 전체 검사는 메인의 병합 게이트에서 돌립니다.

## 9. 묶음 지시 밖의 변경

- `APP/terminal-glyphs.rs`와 검사 파일을 새로 만들고 `APP/lib.rs`에 모듈 한 줄을 더했습니다. 표와 도형이 약 850줄이라 `terminal_surface.rs`에서 뺐습니다.
- `THIRD_PARTY_LICENSES.md`에 도형 정의의 출처를 더했습니다. `LICENSE-XTERM-LINKS`의 MIT 문구가 같은 저작권자를 덮습니다.
- `APP/terminal-input-tests.rs`와 `APP/application-terminal-agent-tests.rs`에 검사를 더했습니다.

## 10. 리뷰 반영(2026-12-23)

### 10.1 실패 기록이 없는 검사

제품 코드를 되돌려 실패를 확인하지 않는 규칙 때문에 아래는 고치기 전의 실패를 실행하지 못했습니다. 고치기 전 모습의 근거는 이렇습니다.

| 항목 | 고치기 전의 근거 |
| --- | --- |
| terminalPreview-6 `terminal_glyphs::tests` 7개 | 캡처 `before-t1-box`·`before-t2-box`에 끊긴 선과 빈 네모가 있음. 화면에 연결된 쪽은 실패를 본 `paint_tests::상자_글자는_글꼴_대신_…`이 단언 |
| terminalPreview-22 링크 hover 밑줄 | 코드 대조뿐임(고치기 전 식은 칸 경계). 막대·밑줄 커서 쪽은 실패를 본 검사가 있음 |
| seen-4 종료·실패 문구 | 코드 대조뿐임(고치기 전은 `egui::Label`에 줄 높이를 줌) |

### 10.2 원본 캡처와 비교하지 못한 항목

원본 터미널 캡처는 `55-terminal` 하나이고 포커스된 막대 커서의 프롬프트 화면입니다.

| id | 까닭 | 대신 확인한 것 |
| --- | --- | --- |
| terminalPreview-23 포커스한 적 없는 터미널의 커서 | 원본 캡처 없음 | `paint_tests::커서는_xterm처럼_처음_포커스하거나_…` |
| terminalPreview-24 셸이 붙기 전의 배경 | 원본 캡처 없음. 몇 프레임만 보여 드라이버로 멈춰 찍을 수 없음 | `input_tests::셸이_붙기_전의_터미널은_…` |
| seen-3 넓은 글자의 커서 | 원본 캡처 없음 | native를 배율 1로 찍음: 한글 위의 블록 커서(`r1-wide-block`)와 밑줄 커서(`r1-wide-underline`)가 16px로 두 칸을 덮고, 막대(`r1-wide-cursor`)는 글자 왼쪽에 놓임 |
| seen-4 종료·실패 문구 | 원본 캡처 없음 | native를 찍음(`r1-exited`): 문구 y 444-459, 단추 글 478-491. 줄 상자 가운데는 `line_box_findings`가 단언 |

### 10.3 고친 것과 검증

- `terminal_surface.rs`의 넓은 칸 배수 `2.0`을 `WIDE_CELL_COLUMNS`로 뺐고, `terminal-glyphs.rs`의 비공개 구조체에 붙은 문서 주석을 지웠습니다. 동작은 같습니다.
- 앱 lib `terminal 터미널` `--test-threads=2` 130개 통과. 나머지 명령은 surfaces QA 13.4절과 같습니다.
- 남은 차이: `has_cursor`는 화면(창, 칸, 탭)마다 있습니다. 탭을 다른 칸이나 창으로 옮긴 뒤 포커스가 없으면 커서가 보이지 않고, 원본은 xterm을 유지해 남습니다. 포커스하면 다시 보입니다.
