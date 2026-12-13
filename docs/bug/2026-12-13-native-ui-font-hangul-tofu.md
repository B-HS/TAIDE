# 데스크톱 native UI 의 한글이 네모(글리프 없음)로 나오는 버그 (user-2)

## 증상

- 사용자가 2026-12-13 에 데스크톱 native 앱(개발 빌드, macOS 27.2, 격리 데이터)을 써 보니 UI(탭, 사이드바, 설정, 메뉴, Markdown 미리보기 등)의 한글이 네모로 나왔습니다.
- 같은 실행 로그에 `native system UI font is unavailable; using font stack` 6회, `native UI font was refused; using fallback fonts` 16회가 찍혔습니다.

## 재현 조건

- macOS, 기본 글꼴 설정(터미널·편집기 글꼴을 지정하지 않음), 한국어 UI 나 한글 파일명·내용.
- 진단(임시 검사, 지움): 실제 시스템 글꼴 DB 로 `terminal_fonts::prepare_requested` 를 부르면 위 두 경고가 정확히 6회·16회 나오고, 적재한 글꼴 바이트가 134,069,668 B(한도 134,217,728 B)였습니다. UI `Proportional` 체인은 `SFNS`, `Helvetica Neue`, `Ubuntu-Light`, `NotoEmoji-Regular`, `emoji-icon-font` 이었고 이 중 한글 글리프를 가진 글꼴은 없었습니다.

## 원인

원인은 두 가지이고 서로 독립입니다.

### 1. UI 글꼴 체인에 CJK 글꼴이 없음 (한글 네모의 직접 원인)

- `native/taide-native-app/src/ui-fonts.rs`(수정 전) 22~28행 `UI_FONT_STACK` 은 원본 `src/shared/styles/global.css` 315행의 이름 목록(`Segoe UI`, `Roboto`, `Helvetica Neue`, `Arial`, `Noto Sans KR`)만 옮겼고, 56~162행 체인은 시스템 글꼴 + 이 목록 + `SansSerif` 질의(macOS 에서 Arial) + egui 기본 글꼴이었습니다.
- macOS 에는 `Noto Sans KR` 이 없고(진단: `named` 결과 none), 나머지 글꼴에도 한글이 없습니다. 원본은 WKWebView 가 이 목록 뒤에 OS 대체 글꼴(한글은 Apple SD Gothic Neo)을 자동으로 붙여서 보였지만, egui 는 체인에 있는 글꼴만 씁니다.
- 편집기·터미널은 원본 `src/shared/lib/font-stack.ts` 1행처럼 `Apple SD Gothic Neo` 를 이름으로 찾는 대체 목록(`terminal_fonts.rs` 수정 전 21행 `FONT_FALLBACKS`)이 있어 한글이 보였고, UI 쪽에만 없었습니다.
- 언제부터: UI 글꼴 스택을 넣은 `40057316`(2026-10-06, `git log -S "Noto Sans KR" -- ui-fonts.rs`)부터입니다. 당시 QA `docs/quality-assurance/2026-10-04-m8-native-ui-fonts.md` 18행이 "CJK/script cascade"를 미완료로 남겼습니다. 검토 구간(62694902..3b5fdeef) 밖입니다.

### 2. 터미널 글꼴이 공유 예산을 먼저 다 써서 UI 글꼴이 거절됨 (경고 22회의 원인)

- `terminal_fonts.rs`(수정 전) 227행 `remaining = TOTAL_FONT_BYTES`(128MiB) 하나를 터미널 → UI(288~292행 `ui_fonts::prepare(..., &mut remaining)`) → 편집기가 차례로 나눠 썼습니다.
- 진단에서 터미널이 먼저 121,655,488 B 를 썼습니다. 같은 파일도 face 마다 파일 전체를 복사합니다: `Menlo.ttc` 2,134,132 B × 4(보통·굵은·기울임·굵은기울임), `AppleSDGothicNeo.ttc` 55,323,000 B × 2(보통 idx 0, 굵은 idx 6), Courier New 계열 4개.
- UI 보통 family 가 `SFNS.ttf` 7,872,432 B 와 `HelveticaNeue.ttc` 4,400,792 B 를 넣자 남은 예산이 148,060 B 가 됐고, 이후 `face_data`(수정 전 445~498행)가 `limit = remaining.min(FONT_BYTES)` 를 넘는 모든 글꼴을 `native terminal font exceeds its byte budget` 으로 거절했습니다. `system_face` 는 이 오류를 그대로 돌려줘 medium·semibold·bold·mono 3개, 6개 family 에서 "system UI font is unavailable"(91행)이 6회, 나머지 스택 face 거절(142행)이 16회 나왔습니다.
- 결과: medium·semibold·bold 가 SF 보통 굵기로, UI 고정폭(Monospace·code semibold·code bold)이 egui 기본 `Hack` 으로 그려졌습니다.
- 거절된 글꼴은 정상 파일이었습니다(진단: 전부 symlink 아님, 64MiB 이하, skrifa 해석 정상, `system_face` 는 예산 16MiB 만 있어도 성공).
- 언제부터: 터미널 굵은·기울임 face(`styled_chain`)를 넣은 `db1729b2`(2026-12-03, followups-4, `git log -S "fn styled_chain"`)부터입니다. 측정한 크기로 계산하면 그 전 합계는 약 121.1MB(터미널 58.1MB + UI 63.0MB)로 한도 안이었습니다. 옛 코드를 실행해 확인하지는 않았습니다. 검토 구간 안의 `bf881429`(followups-5)는 같은 face 를 공유 방식만 바꿔 적재하므로 원인이 아닙니다. `db1729b2` 는 검토 구간 시작 `62694902` 보다 앞섭니다(`git log 62694902..db1729b2` 결과 없음).
- macOS 27 글꼴 변화: 모든 거절 사유가 예산이었고 파일 형식·경로 문제는 없었습니다. 옛 macOS 의 글꼴 크기와 비교한 근거가 없어 macOS 27 변화가 원인이라는 증거는 없습니다. `PingFang.ttc`(78,222,888 B)와 `Apple Color Emoji.ttc`(192,120,460 B)는 face 한도 64MiB 를 넘지만 이 체인은 쓰지 않습니다.
- 기존 검사가 놓친 이유: `ui_fonts::tests::ui_fonts는_os가_선택한_regular_medium_semibold_face와_variation을_실제_renderer에_연결한다` 는 실제 DB 로 `ui_fonts::prepare` 를 직접 부르면서 128MiB 를 새로 줬습니다. 터미널이 먼저 예산을 쓰는 진입 경로(`prepare_requested`)를 지나지 않았습니다.

## 해결

- 공용 CJK 대체 목록 `system_fonts::CJK_FONT_FALLBACKS = ["Apple SD Gothic Neo"]`(원본 `font-stack.ts` 1행과 같은 이름). 터미널·편집기는 `terminal_fonts::fallback_names()`(SFMono-Regular, Menlo + 이 목록)로, UI 는 이 목록을 직접 씁니다. 목록은 한 곳에만 있습니다.
- UI 7개 family(Proportional, medium, semibold, bold, Monospace, code semibold, code bold) 체인의 시스템·스택·generic 뒤, egui 기본 글꼴 앞에 CJK 대체 face 를 붙입니다. 시스템 글꼴 적재의 성공 여부와 상관없이 붙습니다. 모든 family 의 primary face 를 먼저 적재한 뒤 CJK 를 붙이므로 큰 CJK 파일이 다른 family 의 primary face 를 밀어내지 않습니다.
- UI 는 터미널이 이미 적재한 정적 face(`shared`)와 UI 안에서 적재한 face 를 같은 이름으로 재사용합니다. CJK face 는 정확한 굵기가 이미 적재돼 있으면 그것을, 없으면 같은 family 에서 굵기가 가장 가까운 적재 face 를 쓰고, 둘 다 없을 때만 새로 적재합니다. 55MB 짜리 collection 을 굵기마다 다시 복사하지 않기 위해서입니다.
- UI 글꼴은 자기 예산 `ui_fonts::UI_FONT_BYTES`(64MiB)를 쓰고, 터미널·편집기 예산(128MiB)과 나눴습니다. face 당 64MiB 한도, O_NOFOLLOW, 파일 종류·크기·성장 검사는 그대로입니다. 근거: 이 기기에서 임시 진단 검사(실제 시스템 글꼴 DB 읽기 전용, 실행 뒤 지움)를 수정 뒤 코드로 한 번 돌린 실측값 터미널 121,655,488 B(128MiB 안), UI 47,542,816 B(64MiB 안), 경고 0회입니다. 이 수치는 그 1회 실행의 기록이며 저장소에 남은 검사로는 재현되지 않습니다(남긴 검사는 주입 글꼴 DB 만 씁니다). 기기마다 시스템 글꼴 크기가 달라 값도 달라질 수 있습니다.
- 예산 분리(정의 바이트 최대 128MiB → 192MiB)는 이 lane 작업자가 원본에 대응 개념이 없는 자원 한도를 정한 것이고, 사용자 확인을 받은 결정이 아닙니다. 옛 QA `docs/quality-assurance/2026-10-04-m8-native-ui-fonts.md` 14행에 갱신 줄을 달았고, 확정 여부는 lane 결과의 사용자 결정 항목으로 올렸습니다.

## 검증

- 실패 → 통과(앱 lib, 실행 결과는 QA 문서 3절):
  - `ui_fonts::tests::ui_fonts는_시스템_글꼴_적재가_실패해도_ui_굵기_family마다_한글을_cjk_대체_글꼴로_그린다`
  - `ui_fonts::tests::ui_fonts는_시스템_글꼴을_적재해도_시스템_face_뒤에_cjk_대체_글꼴을_붙여_한글을_그린다`
  - `ui_fonts::tests::ui_fonts는_터미널이_적재한_정적_cjk_face를_다시_읽지_않고_가까운_굵기로_ui_family에_공유한다`
  - `terminal_fonts::tests::terminal_fonts는_터미널_글꼴이_공유_예산을_다_써도_ui_굵기_family를_ui_예산으로_적재한다`
- 기존 글꼴 검사 11개는 그대로 통과합니다(`-- fonts` 15 passed).
- 임시 진단(실제 시스템 글꼴 DB 읽기 전용, 지움): 수정 뒤 경고 0회, `Proportional` = `SFNS`, `Helvetica Neue`, `Arial`, `taide-terminal/1`(Apple SD Gothic Neo, 터미널 적재분 재사용), egui 기본. 이 줄과 "해결"의 바이트 수치는 지운 임시 검사의 1회 실행 기록이고, 저장소 검사로 재현되는 근거는 위 4개 검사(주입 DB, egui `has_glyph` 단언)뿐입니다.
- 자동 검사가 확인하는 범위: egui 글꼴 체인이 한글 글리프를 CJK 대체 face 로 해석하는지(`Fonts::has_glyph`)와 예산 분리까지입니다. 실제 화면 픽셀은 사용자 실기입니다(QA 7절).

## 같은 원인으로 함께 고친 화면

- UI medium·semibold·bold 를 쓰는 곳(탭 제목, Problems 제목, 설정 사이드바 등)이 다시 SF 의 해당 굵기로 그려집니다(원인 2).
- UI 고정폭 family 가 egui `Hack` 대신 SF Mono → Menlo → Monaco → Courier New 로 돌아옵니다(원인 2).
- Markdown 미리보기는 같은 7개 family 를 쓰므로 한글이 같은 수정으로 보입니다. 설정 화면 레이블도 같습니다.
- 설정의 글꼴 선택 목록에 나오는 글꼴 이름 미리보기(`font-preview.rs` `rasterize`)는 usvg 로 래스터화하면서 fontdb 전체에서 대체 글꼴을 고르므로 이 체인과 무관합니다.
- 편집기는 터미널·UI 가 예산을 나눠 쓰지 않게 되어 사용자 편집기 글꼴이 예산 부족으로 거절될 가능성이 줄었습니다.

## 남은 위험

- 간체 중국어 전용 글자(简, 汉 등)는 Apple SD Gothic Neo 에 없어 UI·편집기·터미널 모두 여전히 네모입니다. 진단에서 `Hiragino Sans GB`(23,510,656 B)는 다 보였고, `PingFang.ttc` 는 face 한도를 넘었습니다. 공용 목록에 더하면 터미널 예산도 굵기마다 늘어나므로 결정이 필요합니다.
- UI 의 CJK 굵기는 가까운 적재 face 를 쓰므로 원본(AppleSDGothicNeo-Medium·SemiBold)과 달리 medium 한글은 보통, semibold 한글은 굵게 그려집니다.
- epaint 0.36.2 `FontsImpl::new` 는 `font_data` 이름마다 바이트를 복제합니다(`blob_from_font_data`, `epaint-0.36.2/src/text/fonts.rs` 391~396, 981~994). 실제 상주 메모리는 정의 바이트의 약 2배이고, UI 예산을 나눠서 최대 정의 바이트가 128MiB 에서 192MiB 로 늘었습니다. 터미널 스타일 face 재사용(`styled_chain` 의 별칭 이름)도 epaint 에서 복제됩니다(범위 밖).
- 실제 화면의 글꼴 픽셀은 GUI 를 실행하지 않아 사용자 실기로 남습니다.
- `CJK_FONT_FALLBACKS` 는 모든 OS 에서 `Apple SD Gothic Neo` 하나입니다. macOS 가 아닌 곳에서는 이 글꼴이 없어 UI 한글이 여전히 네모일 수 있습니다. 편집기·터미널과 같은 한계이며(원본 `font-stack.ts` 1행도 이 이름 하나), 다른 OS 용 이름을 더할지는 결정 대기입니다.
