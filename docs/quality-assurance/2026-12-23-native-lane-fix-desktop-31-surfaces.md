# fix-desktop-31 surfaces: 미리보기 화면을 원본과 맞춤

> 작성일: 2026-12-23 · lane `fix-desktop-31` 2/2 · 기준 커밋 `edb2c057` + 앞 묶음(terminal)의 미커밋 변경
> 원본: `old-taide`(v0.3.0). finding 전문: `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-31-surfaces.md`
> 경로 약어 `UI` = `native/taide-native-ui/src`, `APP` = `native/taide-native-app/src`.
> 캡처와 비교 그림: `TAIDE-lanes/parity/lanes/fix-desktop-31/{shots,compare}`(저장소 밖). `before-s1-*`가 고치기 전, `s1-*`가 고친 뒤(배율 1), `s2-*`가 배율 2입니다.

## 1. id별 판정

| id | 판정 | 고친 곳 | 검사 |
| --- | --- | --- | --- |
| terminalPreview-5 마크다운 도구 줄 | fixed | `APP/editor-markdown.rs` `toolbar`, 호출 `APP/domains/editor.rs` | `editor_markdown::tests::마크다운_도구_줄은_…` |
| terminalPreview-7 시트 칸 테두리 | fixed | `APP/preview_spreadsheet_surface.rs` | `preview_status::parity_tests::시트_표는_원본_border_collapse처럼_…` |
| terminalPreview-8 시트 열 폭 | fixed | 같은 파일 `column_lines` | 같은 검사, `시트_표가_영역보다_넓으면_…` |
| terminalPreview-9 정렬 없는 머리글 칸 | fixed | `APP/editor-markdown-parse.rs` | `editor_markdown_parse::tests::정렬을_적지_않은_표는_…` |
| terminalPreview-10 PDF·HWP 도구 줄 가운데 | fixed | `APP/preview_pdf_surface.rs` `bar`(HWP도 씀) | `parity_tests::pdf와_hwp의_도구_줄은_…` |
| terminalPreview-11 회전 표시 | fixed | `APP/preview_status.rs` `spinner` | `parity_tests::불러오는_중의_회전_표시는_…` |
| terminalPreview-12 알림과 겹친 web view | partial(남은 것: 실제 창 확인. 도움말은 그대로 가림. 13.2절) | `UI/toast.rs` `covered_area`, `APP/preview_web_view.rs` `uncovered`·`sync`, `APP/domains/preview.rs` | UI `알림이_덮은_자리는_…`, 앱 `preview_web_view::tests::알림과_겹친_web_view는_…` |
| terminalPreview-17 읽기 전용 띠 | fixed | `APP/domains/editor.rs` `read_only_notice` | 실제 App `실제_파일_크기_등급은_…`에 띠 단언 추가 |
| terminalPreview-18 긴 파일 이름 | fixed | `APP/preview_status.rs` | `parity_tests::지원하지_않는_파일의_긴_이름은_…` |
| terminalPreview-19 안내 글의 줄 높이 | fixed | `APP/preview_status.rs`, 빈 시트는 같은 `show_empty`를 씀 | `parity_tests::미리보기_안내와_빈_시트의_글은_…` |
| terminalPreview-20 도구 줄 높이 37 | fixed | `APP/preview_pdf_surface.rs` `bar` | `parity_tests::pdf와_hwp의_도구_줄은_…` |
| terminalPreview-21 선택한 슬라이드 hover | fixed | `APP/preview_presentation_surface.rs` | `parity_tests::선택한_슬라이드도_…` |
| terminalPreview-26 줄 상자 안 글자 | fixed | `UI/editor-markup*.rs`, 시트·프레젠테이션·PDF·HWP 글 | UI `미리보기의_문단_제목_목록_인용_표_코드_글자는_…`, 앱 `parity_tests`의 `line_box_findings` 단언 |
| terminalPreview-27 할 일 체크 상자 | fixed | `UI/editor-markup-marks.rs`(새 파일), 코드가 든 할 일은 `UI/editor-markup-preview.rs` | UI `할_일_체크_상자는_원본_캡처처럼_…`, `코드가_든_할_일의_체크_상자도_…` |
| missed-terminalPreview-1 분할선 더블클릭 | fixed | `APP/editor-markdown.rs` `regions` | `editor_markdown::tests::분할선을_두_번_누르면_…` |

실제 앱 경로: `main.rs` → `NativeApplication` → 편집기는 `show_editor` 안의 `editor_markdown`, 나머지는 `show_preview_tab`. 3절의 캡처는 실제 앱의 `eframe::App`으로 찍었습니다.

## 2. 캡처로 새로 찾은 차이

| id | 차이 | 원본 근거 | 고친 곳과 검사 |
| --- | --- | --- | --- |
| seen-1 | 목록의 점이 지름 3px이고 본문 9px 앞 | 원본 캡처의 화소: 지름 5px, 본문 16px 앞, baseline 7px 위 | `editor-markup-marks.rs` `bullet`, `목록의_점은_…` |
| seen-2 | 인용 본문이 2px 왼쪽, 선의 가운데가 왼쪽 끝에 놓임 | `markdown-preview.tsx` 8 `border-l-2 pl-3` | `인용은_원본_border_l_2와_…` |
| seen-3 | 마크다운 표의 행 주기 28px(원본 29px), 열이 1px씩 좁음 | 같은 파일 19 `border-collapse`, 캡처의 선 541·570·599·628 | `editor-markup-table.rs`, `표는_원본_border_collapse처럼_…` |
| seen-4 | 코드 블록 끝에 빈 줄 하나가 더 있어 20px 높음 | 원본 코드 블록 54px, native 74px | `editor-markup-preview.rs`, `코드_블록은_원본_pre처럼_…` |
| seen-5 | 링크 밑줄이 글자에서 떨어져 줄 상자 바닥에 그려짐 | 캡처의 밑줄 y 219, baseline 218 | `editor-markup-text.rs` `paint_decorations`, `미리보기_링크의_밑줄은_…` |
| seen-6 | 한글이 띄어쓰기에서만 줄이 바뀌어 오른쪽이 비어 보임 | 캡처의 '들어 있 / 습니다' | 같은 파일 `Flow`, `미리보기의_한글_문단은_…`, `자기_폭에_맞춘_자리의_한글은_…` |
| seen-7 | 시트 탭과 슬라이드 행의 초점 테두리가 공용 모양이 아님(색은 `visuals.selection.stroke`, 누른 뒤 코드가 준 초점에도 그림) | 원본 button에 초점 모양 없음(foundation QA 1절) | `ui_focus::paint_outline`로 바꿈. `parity_tests::시트_탭과_슬라이드_행은_…` |

## 3. 측정(배율 1)

원본 본문은 y 129에서 시작합니다. native는 고치기 전 135, 고친 뒤 132입니다. 남은 3px은 breadcrumb 아래 틈이고 `fix-desktop-32`의 editorBody-4가 고칩니다. 아래 표는 본문 시작을 뺀 값입니다.

| 자리(`50-markdown-preview`) | 원본 rows / columns | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| h1 | 37-59 / 873-1002 | 34-56 / 873-1004 | 37-59 / 873-1004 |
| 문단 첫 줄 | 77-90 / 873-1100 | 73-86 / 873-1100 | 77-90 / 873-1100 |
| 문단 둘째 줄 | 99-112, '습니다.' | 96-109, '있습니다.' | 100-113, '습니다.' |
| h2 '목록' | 139-157 | 137-155 | 140-158 |
| 목록의 점 | 178-183 / 877-882 | 177-180 / 884-887 | 178-183 / 877-882 |
| 끝난 일의 상자 | 255-267 / 893-905, ink 115.8 | 252-261 / 894-904, ink 30.1 | 255-267 / 893-905, ink 113.7 |
| 남은 일의 상자 | 276-286 / 894-904, ink 84.8 | 배경과 구분되지 않음 | 276-286 / 894-904, ink 83.4 |
| 인용 글 왼쪽 | 888 | 886 | 888 |
| 링크 밑줄 | 90-91 | 94-95 | 90-91 |
| 코드 블록 높이 | 54 | 74 | 54 |

| 자리 | 원본 | 고치기 전 | 고친 뒤 |
| --- | --- | --- | --- |
| 도구 줄 아이콘(`50-markdown-source`) | 줄 위에서 9-23 / 1373-1387 | 5-27 / 1377-1399(상자 포함) | 9-23 / 1373-1387 |
| 도구 줄 아래 선 | 줄 위에서 31-32 | 없음 | 31-32 |
| 시트 가로선(`51-csv`, x 500) | 98, 123, 148, 173, 198, 223 | 같은 자리에 2px(안쪽) | 98, 123, 148, 173, 198, 223, 모두 1px |
| 시트 세로선(y 160) | 297, 537, 819, 1119, 1399 | 297, 564-565, 842-843, 1123-1124, 1399 | 297, 533, 822, 1120, 1399 |
| 시트 탭 글 | 76-86 / 314-350 | 75-85 | 76-86 / 314-350 |
| PDF 도구 줄(lane이 만든 문서) | 코드 계산 37px, 가운데 848.5 | 36px, 840.5(코드 계산) | 65-102, 가운데 848.5 |

- 시트 열 폭은 원본 캡처에서 240·282·300·280이고 내용 폭(글 + 17)의 비율로 계산한 값과 1px 안에서 같습니다(terminalPreview-8의 확인). native의 세로선이 조금 다른 것은 깨진 글자(csv의 인코딩)를 그리는 대체 글꼴의 폭이 달라서입니다.
- 마크다운 표의 세로선(x)은 원본 873·914·948·1005, 고치기 전 873·913·946·1002, 고친 뒤 873·915·949·1007입니다. 열 폭은 원본 41·34·57, 전 40·33·56, 후 42·34·58입니다. 1·3열이 1px 넓은 까닭은 13.2절에 있습니다.
- 배율 2로 찍은 화면에서 체크 상자, 점, 표의 선, 밑줄이 번지지 않습니다.
- `54-json`에서 보이는 차이(본문이 3px 아래, 키와 true의 색)는 `fix-desktop-32`의 editorBody-4와 6입니다.

## 4. 원본 근거와 정한 규칙

- **체크 상자**: 원본 캡처의 화소 표에서 정했습니다. 앱 테마와 관계없이 흰 상자이고 끝난 일은 12px에 회색 체크, 남은 일은 10px 흰 상자 둘레에 검정 25% 고리입니다. 메인 지시는 '캡처에 보이면 그 모양'이라 13px 상자 안을 쓰지 않았습니다. 상자는 글자 baseline보다 2px 아래에서 끝납니다.
- **목록의 점**: 원본의 값은 글꼴 14px 하나로만 쓰이므로 상수로 두었습니다. `type`으로 지정한 원과 사각형도 같은 자리와 크기입니다(원본 캡처 없음).
- **밑줄과 취소선**: epaint는 줄 상자 기준으로 긋고 `line_text`가 글자와 함께 더 내려서 쓸 수 없습니다. 밑줄은 baseline 1px 아래, 굵기는 글꼴 크기의 1/16입니다. 취소선은 baseline에서 ascent의 1/3 위입니다(원본 캡처 없음, WebKit의 일반 동작을 근거로 정함).
- **한글 줄바꿈**: epaint 0.36.2 `font.rs` 877은 한글을 줄바꿈 자리로 치지 않습니다. 한글이 든 글은 미리 폭을 재어 원본이 줄을 바꾸는 자리에 줄바꿈 문자를 넣습니다. 줄 끝의 빈칸은 줄바꿈으로 바뀝니다. 접근성 이름은 원래 글입니다. 마크다운 미리보기에만 적용했습니다.
- **표의 선**: 이웃 칸이 1px 선 하나를 함께 쓰고 칸의 왼쪽과 위에 둡니다. 열 폭은 글 폭을 올림한 정수라 선이 번지지 않습니다.
- **알림과 web view**: 겹치면 숨기는 대신, 알림이 덮지 않는 가장 넓은 쪽으로 web view를 줄입니다. 알림이 떠 있는 동안에도 미리보기가 사라지지 않고 알림의 단추도 누를 수 있습니다. 남는 곳이 없을 때만 숨깁니다. 메뉴와 끌기 중에 숨기는 동작은 그대로입니다. 줄인 만큼은 앱 배경이 보입니다.
- **PDF 쪽 그림자**: 공용 `css_shadow`로 바꿨습니다(원본 `shadow`의 첫 번째 그림자).

## 5. 원본과 다르게 남은 점

- 문단 줄 높이 22.75px을 egui가 화면 화소로 반올림합니다(배율 1·2 모두 23). 여러 줄 문단이 이어지면 줄마다 0.25px씩 아래로 밀립니다. 표본 문서에서는 둘째 줄부터 1px입니다.
- 시트 본문 행의 글이 배율 1에서 원본보다 1px 아래입니다(원본 131-140, native 132-141). 머리 행과 시트 탭은 같습니다. 글의 baseline이 정확히 반 화소에 놓이고 원본이 본문 행만 내림한 것으로 보입니다. 배율 2에서는 반 화소를 그릴 수 있어 차이가 없을 것으로 계산했지만 원본의 배율 2 캡처가 없어 확인하지 못했습니다.
- 원본은 `g`·`y`처럼 아래로 내려오는 글자에서 밑줄을 끊습니다. native는 끊지 않습니다. 한글과 대부분의 글자에서는 같습니다.
- 도움말은 여전히 web view 뒤에 가립니다. 메인 채택 결정(`docs/utils/2026-12-13-native-fix-lanes/fix-desktop-31.json`의 terminalPreview-12)이 알림만 고치도록 정했습니다.
- 읽기 전용 띠 아래에 egui 간격 3px이 남습니다(원본은 띠와 본문이 붙음). breadcrumb 아래의 같은 틈을 `fix-desktop-32`가 고치므로 병합한 뒤 함께 확인합니다.
- 알림이 새로 뜬 첫 프레임은 web view가 아직 줄지 않습니다(web view를 알림보다 먼저 배치). 그 프레임의 알림은 투명합니다.
- raw HTML의 라디오는 egui 모양 그대로입니다(원본 캡처 없음).

## 6. 바뀐 기대값

| 검사 | 전 | 후 | 원본 근거 |
| --- | --- | --- | --- |
| UI `tests/editor-markup-preview.rs`의 표 검사 | 칸의 선이 칸 경계에 걸침 | 경계 안쪽 1px(`grid_line`으로 바꿔 비교) | 캡처의 선 자리 |
| 같은 파일 인용 2건 | 2px 선분 | 폭 2px 사각형 | `border-l-2` |
| 같은 파일 할 일 2건 | 13px egui 상자 | 12px 도형 | 캡처의 화소 |
| 같은 파일 점·원·사각형 2건 | 글자 '•' 등 | 5px 도형 | 캡처의 화소 |
| 같은 파일 한중일 줄바꿈 | 글이 그대로 | 줄바꿈 문자를 뺀 글이 그대로 | 4절 |
| 앱 `실제_app_spreadsheet_시트_탭은_…` | 첫 칸 글의 가운데가 행 가운데 | 위 1px 선을 뺀 나머지의 가운데 | 캡처에서 머리 행의 baseline이 같음 |
| 앱 `tests/preview-pdf.rs`·`preview-hwp-host.rs`의 회전 표시 찾기 | 굵기 3 호 | `LoaderCircle` texture | `pdf-preview.tsx` 125 |

## 7. 실패에서 통과까지

- 고치기 전에 실행해 실패를 본 검사: UI `editor-markup-parity.rs` 8개 전부, 앱 `parity_tests` 7개 전부, `마크다운_도구_줄은_…`, `분할선을_두_번_누르면_…`, `정렬을_적지_않은_표는_…`, `실제_파일_크기_등급은_…`의 띠 단언.
- 실패 기록이 없는 검사: `알림이_덮은_자리는_…`과 `알림과_겹친_web_view는_…`은 새 함수와 함께 썼습니다. `시트_탭과_슬라이드_행은_…`은 고친 뒤에 더했습니다.
- 리뷰 반영에서 고치기 전에 실행해 실패를 본 검사: `자기_폭에_맞춘_자리의_한글은_…`, `코드가_든_할_일의_체크_상자도_…`(13.1절).
- 처음 쓴 단언을 고친 것: 시트 폭 검사는 글 폭을 올림해 비교하도록, 좁은 영역은 둘째 선이 보이는 폭으로 바꿨습니다. 마크다운 표의 칸 폭도 올림해 비교합니다.

## 8. 그리기 시간

UI 검사 빌드(디버그), 400x900, 문단 1,000개를 모두 배치한 프레임의 20회 평균입니다. 재는 검사는 잰 뒤 지웠고 고치기 전 값은 재지 못했습니다.

| 글 | 링크 없음 | 전부 링크 |
| --- | ---: | ---: |
| 한글(약 15만 자) | 47.3ms | 57.6ms |
| 영문(약 15만 자) | 12.7ms | 23.6ms |

한글이 느린 것은 줄바꿈 자리를 프레임마다 다시 찾기 때문입니다.

## 9. 검증

target은 `TAIDE-lanes/targets/fix-desktop-31`, 모두 `--locked --offline`입니다. 아래는 리뷰 반영 전의 코드에서 실행한 결과이고, 마지막 코드의 결과는 13.4절에 있습니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --all-targets --features native-host,inspection` | 종료 0 |
| UI `cargo test --features native-host,inspection`(필터 없음) | 1,338개 통과, 실패 0 |
| UI `cargo clippy --all-targets --features native-host,inspection -- -D warnings` | 종료 0 |
| 앱 `cargo check --all-targets`, `--features inspection` | 종료 0 |
| 앱 `cargo clippy --all-targets -- -D warnings`, `--features inspection` | 종료 0 |
| 앱 lib `preview markdown markup spreadsheet pdf hwp presentation html web_view file_loading toast string_audit project_rail tooltip breadcrumb error_boundary documentation` `--test-threads=2` | 303개 통과 |
| 앱 통합 `preview-hwp-host` `preview-pdf` `preview-presentation-host` `preview-spreadsheet-host` | 16개 통과 |
| UI·앱 `cargo fmt -- --check` | 종료 0 |

실행하지 않은 것: 필터 없는 앱 전체 검사(메인의 병합 게이트), `taide-remote-web` wasm check(crate가 지워짐). HTML·비디오 미리보기는 드라이버에 창이 없어 캡처하지 못했습니다.

## 10. 묶음 지시 밖의 변경

- `UI/line-text.rs`: `centered_at`을 crate 안에서 쓰도록 공개했습니다. 밑줄과 코드 배경이 글자와 같은 반올림을 써야 합니다.
- `APP/preview_web_view.rs`: web view의 자리를 정하는 곳이라 알림 판정을 여기에 넣었습니다.
- `APP/domains/editor.rs`: 읽기 전용 띠 외에 도구 줄 호출에 색과 도움말을 넘깁니다.
- 새 파일: `UI/editor-markup-marks.rs`, `UI/editor-markup-text.rs`, `UI/../tests/editor-markup-parity.rs`, `APP/preview-parity-tests.rs`.

## 11. 사용자 실기

- [ ] HTML이나 비디오 미리보기를 창 오른쪽 아래까지 띄우고 알림을 냈을 때 알림이 보이고, 미리보기가 알림 위쪽으로 줄었다가 돌아오는지
- [ ] 한글이 긴 마크다운 문서의 줄바꿈이 원본과 같은지
- [ ] 밝은 테마에서 할 일 목록의 남은 일 상자가 보이는지(원본 캡처는 어두운 테마뿐)
- [ ] 마크다운 분할선을 두 번 눌러 반반으로 돌아오는지
- [ ] Retina 화면에서 시트 본문 글의 세로 자리

## 12. 테스트 부채

- 아주 긴 한글 문서의 프레임 시간: 10만 자가 넘는 문서에서 스크롤이 끊기면 `Flow`의 줄바꿈 자리를 문단마다 저장합니다. 지금은 출시 빌드에서 재지 않았습니다.
- 실제 WKWebView의 크기를 알림 애니메이션마다 바꾸는 비용: 창 없는 검사로는 잴 수 없습니다. 비디오를 보는 중 알림에서 끊기면 알림이 멈춘 뒤의 자리로 한 번만 줄입니다.
- 한 줄에 글꼴이 섞인 문단(코드와 본문)의 baseline: 줄 상자 가운데 검사만 있고 서로의 baseline은 비교하지 않습니다. 캡처에서는 맞습니다.

## 13. 리뷰 반영(2026-12-23)

### 13.1 고친 결함

| 결함 | 원인과 수정 | 검사(실패 → 통과) |
| --- | --- | --- |
| 자기 글 폭에 맞춘 자리의 한글이 자리가 있는데도 마지막 글자만 다음 줄로 넘어감(seen-6이 만든 회귀) | `Flow`가 `wrap.max_width`를 그대로 비교했습니다. galley 폭은 1/32로 반올림되어 실제 글보다 조금 좁을 수 있어 epaint는 0.5를 더한 `effective_wrap_width()`로 비교합니다. 같은 값을 쓰게 했습니다(`UI/editor-markup-text.rs`) | `자기_폭에_맞춘_자리의_한글은_…`. 문구 8개를 할 일·가운데 칸·오른쪽 칸에 놓습니다. 고치기 전 '명령을 실행합니다'가 세 자리 모두에서 '실행합니 / 다'로 갈렸습니다 |
| 코드가 든 할 일의 체크 상자가 글보다 5px 위에 있음(다시 찍다가 찾음, terminalPreview-27) | 글만 있는 할 일은 상자를 baseline에 맞추지만 코드·입력이 섞인 할 일은 줄 위에 붙였습니다. 이제 둘 다 첫 줄의 baseline에 맞춥니다(`UI/editor-markup-preview.rs`) | `코드가_든_할_일의_체크_상자도_…`. baseline에서 상자 가운데까지 -9 → -4(글만 있는 할 일과 같음) |

- 리뷰가 든 예(`<p align="center">`)는 native 문서 모형에 문단 정렬이 없어 왼쪽 정렬로 그려집니다. 실제로 이 결함에 닿는 곳은 코드가 든 할 일과, 블록이 든 표 칸(`<td align="center"><p>…`)입니다.
- 실제 앱 화면으로도 확인했습니다. 두 결함의 문구를 모두 담은 `fit.md`를 연 `r1-fit-preview`에서 할 일 3개와 칸 2개가 모두 한 줄이고 상자가 글과 나란합니다.

### 13.2 판정과 근거를 고친 것

- **terminalPreview-12는 partial로 내렸습니다.** 도움말은 메인 채택 결정으로 범위 밖이지만, 알림이 뜰 때 실제 WKWebView가 비켜나는지는 창이 있어야 볼 수 있어 확인하지 못했습니다. 자동 검사는 `covered_area`와 `uncovered` 두 함수까지이고, `domains/preview.rs`가 알림의 자리를 `sync`에 넘기는 연결은 단언하지 않습니다. web view를 줄이는 것은 원본에 없는 동작이라 알림마다 HTML이 다시 배치되고 비디오 크기가 바뀝니다.
- **seen-7의 설명이 틀렸습니다.** egui는 마우스로 눌러도 이 단추들에 초점을 주지 않아, 고치기 전에도 누르기만 해서는 테두리가 나타나지 않았습니다. 바뀐 것은 키보드 초점 테두리의 색이 공용 `ring`이 된 것과, 누른 뒤 코드가 초점을 준 경우에 그리지 않는 것입니다. 새 검사가 둘 다 단언합니다. 제품 코드를 되돌리지 않는 규칙 때문에 고치기 전의 실패는 실행하지 못했습니다.
- **seen-3의 열 폭**을 3절에 더했습니다. 원본은 배율 1에서 글 폭을 정수로 만들어 1열이 24 + 17 = 41, 3열이 40 + 17 = 57입니다. native의 글 폭은 24.2와 40.3이고 올림해 42와 58이 됩니다. 배율 1의 정수 글자 폭은 흉내 내지 않기로 정한 차이라 그대로 둡니다.

### 13.3 원본 캡처와 비교하지 못한 항목

| id | 까닭 | 대신 확인한 것 |
| --- | --- | --- |
| terminalPreview-11 회전 표시 | 원본 캡처 없음. 큰 문서를 읽는 동안만 보여 드라이버로 멈춰 찍을 수 없음 | `parity_tests::불러오는_중의_회전_표시는_…`이 크기·색·1초 1회전을 단언 |
| terminalPreview-17 읽기 전용 띠 | 원본 캡처 없음(표본에 20MB가 넘거나 인코딩이 깨진 파일이 없음) | native를 찍어 잼(`r1-read-only`): 띠 y 100-124(24px), x 297부터 오른쪽 끝까지, 글 x 309(여백 12)·y 104-120. 코드의 px-3 py-1 text-xs와 같음 |
| terminalPreview-18 긴 파일 이름 | 원본 캡처 없음. 파일을 읽지 못했을 때만 보이는 안내라 표본으로 만들 수 없음(깨진 그림은 원본처럼 이름만 보임) | `parity_tests::지원하지_않는_파일의_긴_이름은_…`이 448px과 여백 16을 단언 |
| terminalPreview-21 선택한 슬라이드 hover | 원본 캡처는 hover가 적용되지 않고 표본에 pptx가 없음 | `parity_tests::선택한_슬라이드도_…`이 실제 화면 함수에서 hover 색을 단언 |
| seen-7 초점 테두리 | 원본에 초점 모양이 없어 비교할 대상이 없음 | `parity_tests::시트_탭과_슬라이드_행은_…` |

### 13.4 검증(마지막 코드)

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --all-targets --features native-host,inspection` | 종료 0 |
| UI `cargo test --features native-host,inspection`(필터 없음) | 1,340개 통과, 실패 0 |
| UI `cargo clippy --all-targets --features native-host,inspection -- -D warnings` | 종료 0 |
| 앱 `cargo check --all-targets`, `--features inspection` | 종료 0 |
| 앱 `cargo clippy --all-targets -- -D warnings`, `--features inspection` | 종료 0 |
| 앱 lib `preview markdown markup spreadsheet pdf hwp presentation html web_view file_loading toast string_audit documentation` `--test-threads=2` | 259개 통과 |
| 앱 lib `terminal 터미널` `--test-threads=2` | 130개 통과 |
| 앱 통합 `preview-hwp-host` `preview-pdf` `preview-presentation-host` `preview-spreadsheet-host` | 16개 통과 |
| UI·앱 `cargo fmt -- --check` | 종료 0 |

함께 고친 작은 것: `preview_status.rs`의 회전 중심을 상수로 뺐습니다.
