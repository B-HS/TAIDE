# 2026-12-13 native lane fix-desktop-2 1/3: fonts (font-memory, font-cjk)

lane `fix-desktop-2`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-2`(브랜치 `lane/fix-desktop-2`). 시작 시 미커밋 변경은 없었습니다. 출발점은 `2026-12-13-native-lane-fix-desktop-ui-fonts.md`(이하 "앞 QA") 3.1·8·9절입니다.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| font-memory | fixed. 같은 글꼴 파일은 앱 전체에서 `&'static [u8]` 버퍼 하나를 두고 모든 face·family가 `Cow::Borrowed`로 함께 씁니다(face는 index·tweak만 다름). 예산은 한 번의 적재(`prepare_requested`)에서 파일당 한 번만 줄어듭니다. 실제 RSS 비교는 사용자 실기(8절) | `native/taide-native-app/src/system_fonts.rs`(공유 버퍼 저장소·`Ledger`), `terminal_fonts.rs`(`face_data`·예산), `ui-fonts.rs`, `editor-fonts.rs` | 앱 lib `terminal_fonts::tests::terminal_fonts는_같은_글꼴_파일의_보통_굵은_기울임_face가_한_버퍼를_함께_쓰고_예산을_파일당_한_번만_줄인다`, `ui_fonts::tests::ui_fonts는_터미널이_적재한_가변_cjk_글꼴_파일을_ui_굵기마다_다시_읽지_않고_같은_버퍼에_굵기_tweak만_달리_쓴다` |
| font-cjk | fixed. macOS 시스템 글꼴 DB에서는 CoreText가 언어별로 고르는 CJK 글꼴(앱 로케일 언어 → 사용자 선호 언어 → ja·ko·zh-Hans·zh-Hant 순)을 UI·편집기·터미널 체인 끝에 붙이고, 그 밖(주입 DB, CoreText 결과 없음, macOS 밖)에서는 이름 목록 Apple SD Gothic Neo·Hiragino Sans·Hiragino Sans GB를 같은 언어 순서로 씁니다. CoreText 호출 함수(`os_fallbacks`) 자체는 남기는 자동 검사가 없고 임시 진단 1회로 확인했습니다(3.2절). 픽셀은 사용자 실기 | `system_fonts.rs`(`languages`, `cjk_fallbacks`, `ordered_fallbacks`, `os_fallbacks`), `terminal_fonts.rs`, `editor-fonts.rs`(`Families.language`), `ui-fonts.rs` | `ui_fonts::tests::ui_fonts는_cjk_대체_목록의_일본어_글꼴까지_붙여_ja와_ko_로케일의_시스템_ui_글꼴_기호를_뺀_모든_글자를_ui_굵기_family마다_글리프로_해석한다`, `ui_fonts::tests::ui_fonts는_cjk_예산이_모자라면_앱_로케일_언어의_대체_글꼴을_먼저_적재하고_나머지는_건너뛴다`, `system_fonts::tests::system_fonts는_cjk_대체_언어를_앱_로케일_사용자_선호_언어_기본_cjk_언어_순서로_중복없이_세운다`, `system_fonts::tests::system_fonts는_os가_고른_대체_face를_그_순서대로_쓰고_db에_없는_face는_건너뛰며_하나도_없으면_이름_목록을_쓴다`, `system_fonts::tests::system_fonts는_face_한도를_넘는_대체_글꼴을_건너뛰고_다음_후보를_앱_로케일_언어_순서로_고른다` |

검사 fixture: 저장소의 OFL 글꼴 `native/taide-remote-web/web/fonts/NotoSansKR-Variable.ttf`(10,414,588 B)·`NotoSansJP-Variable.ttf`(9,589,900 B)를 읽기 전용 `Source::File`로 주입 DB에 넣고, 필요한 검사에서만 family 이름을 이름 목록의 이름으로 바꿉니다. 같은 파일 face 공유 검사는 egui 내장 Hack으로 만든 3-face TTC를 임시 디렉터리에 써서 씁니다. 남긴 검사는 실제 시스템 글꼴 DB를 읽지 않습니다.

## 2. 원본 근거

- `src/shared/styles/global.css` 315: `font-family: -apple-system, BlinkMacSystemFont, 'Segoe UI', Roboto, 'Helvetica Neue', Arial, 'Noto Sans KR', sans-serif;`. 목록에 없는 글자는 WebKit이 OS 대체 글꼴로 그립니다.
- `src/shared/lib/font-stack.ts` 1: `MONOSPACE_FONT_FALLBACK_STACK = ['ui-monospace', 'SFMono-Regular', 'Menlo', '"Apple SD Gothic Neo"', 'monospace']`. 편집기·터미널은 이 목록 뒤에 OS 대체 글꼴이 붙습니다.
- `src/app/providers/locale-provider.tsx` 17: `document.documentElement.lang = locale.id`. WebKit의 CJK 대체 글꼴 선택은 문서 언어(= 앱 로케일)를 먼저 따르고, 그다음 OS 선호 언어를 따릅니다. 메인 채택 결정 3("앱 로케일의 언어, 사용자 선호 언어 순")과 같은 순서입니다.
- 앱은 ja 로케일을 제공합니다(`crates/taide-locale/resources/locales/ja.json`).

## 3. 진단 (이 lane 예외로 허용된 임시 검사, 실행 뒤 지움)

허용 근거: 이 lane 작업자 지시문의 "이 lane 에만 적용되는 예외" 줄(fonts 묶음의 원인 진단과 실측에 한해 실제 시스템 글꼴 목록을 읽기 전용으로 읽는 임시 검사 허용, 커밋 대상에 남기지 않음). `ui-fonts.rs` tests에 임시 검사 `temp_diagnose_font_memory_and_cascade`를 넣어 `crate::system_fonts::database()`와 CoreText를 읽기 전용으로 읽고 `--nocapture`로 출력했습니다. 글꼴 파일은 읽기만 했습니다. 확인 뒤 지웠습니다(`rg -n "DIAG|temp_diag|eprintln|TEMP_DIAG"` 네 글꼴 파일 결과 없음). 아래 수치는 이 기기(macOS, 선호 언어 `en-KR, ko-KR, ja-KR`)의 1회 실행 기록이며 저장소에 남은 검사로는 재현되지 않습니다.

### 3.1 정의 바이트와 복제 횟수 (기본 설정, `prepare_requested(system DB, 기본 Families)`)

epaint 0.36.2 `FontsImpl::new`(`fonts.rs` 981~994)는 `font_data` 이름마다 `blob_from_font_data`(391~396)로 `data.clone().font`를 만듭니다. `Cow::Owned(Vec)`이면 이름마다 바이트 전체가 한 번 더 복사되고, `Cow::Borrowed(&'static [u8])`이면 포인터만 복사됩니다. `Fonts::begin_pass`(728~743)가 atlas가 차거나 옵션이 바뀌어 `FontsImpl`을 다시 만들 때도 같습니다. vendored fork(`native/vendor/egui-input`)는 epaint를 포함하지 않고, 이 동작은 fork를 고치지 않고 `Borrowed`로 바꾸는 것만으로 피할 수 있습니다.

| 항목 | 수정 전 | 수정 뒤 |
| --- | ---: | ---: |
| `font_data` 이름 수 | 28 | 52 |
| 서로 다른 바이트 버퍼 | 28 | 21 |
| 정의가 잡은 바이트(서로 다른 버퍼 합, egui 내장 5개 1,554,976 B 포함) | 170,612,324 | 111,155,472 |
| 그 가운데 시스템 글꼴 파일 바이트 | 169,057,348 (전부 `Owned`) | 109,600,496 (전부 `Borrowed`) |
| epaint가 이름마다 더 복사하는 바이트(`Owned` 이름의 합) | 169,057,348 | 0 |
| 정의 + epaint 복사 추정 | 339,669,672 | 111,155,472 |
| 같은 글꼴 집합만 비교(새 CJK 글꼴 4파일 35,125,016 B 제외) | 338,114,696 | 74,475,480 |

- 수정 전 파일별 복사 횟수(정의 기준, epaint가 이름마다 같은 수만큼 한 번 더 복사): `Menlo.ttc` 2,134,132 B × 4, `AppleSDGothicNeo.ttc` 55,323,000 B × 2, `SFNS.ttf` 7,872,432 B × 4, `HelveticaNeue.ttc` 4,400,792 B × 3, `SFNSMono.ttf` 218,796 B × 3, 나머지 1. 터미널·편집기 쪽 121,655,488 B, UI 쪽 47,401,860 B(+codicon 140,956 B = 앞 QA의 47,542,816 B)로 앞 QA·메인 실측과 같습니다.
- 수정 뒤에는 모든 파일이 1개 버퍼이고(복사 1), 새로 붙은 CJK 글꼴 `ヒラギノ角ゴシック W4.ttc` 7,242,460 B, `W7.ttc` 3,603,380 B, `Hiragino Sans GB.ttc` 23,510,656 B, `CJKSymbolsFallback.ttc` 768,520 B도 각 1개입니다.
- 이름 수가 는 것은 CJK face와 굵기별 face가 늘었기 때문이고, 이름마다 epaint `FontFace`(harfrust 정보·캐시)는 따로 생깁니다. 이 부분의 상주 메모리는 측정하지 않았습니다(9절).

### 3.2 CoreText 기본 cascade 목록과 실제 대체 face

- `CTFontCopyDefaultCascadeListForLanguages(시스템 글꼴, ["ja","ko","en"])`는 41개를 돌려주고, CJK 항목은 `.AppleJapaneseFont-Regular`, `.AppleKoreanFont-Regular`, `.AppleSimplifiedChineseFont-Regular`, `.AppleTraditionalChineseFont-Regular`, `.AppleHongKongChineseFont-Regular`, `.AppleMacaoChineseFont-Regular` 같은 가상 대체 글꼴입니다. 파일 URL이 없고(fontdb에 없음), `CTFontCreateForString`·`CTFontCreateForStringWithLanguage`를 이 항목에 부르면 자기 자신을 돌려주며, 지원 언어 목록도 일본어·한국어 항목은 키릴 언어 목록이라 언어를 알 수 없었습니다. 순서는 언어 목록을 따릅니다(`["ja",…]`이면 Japanese 먼저, `[]`·`["en"]`·`["ko"]`는 이 기기 선호 언어대로 Korean 먼저, `["zh-Hans"]`는 SimplifiedChinese 먼저).
- 그래서 native는 같은 cascade를 따르는 `CTFontCreateForStringWithLanguage(시스템 글꼴, 표본 글자, 언어)`로 실제 face를 얻습니다(표본 `あ 検 한 简 這`, 언어는 `languages()` 순서). 시스템 글꼴과 고정폭 시스템 글꼴의 결과가 같았습니다.
  - 언어 없음·`ko`: 検 → `.HiraKakuInterface-W4`(`ヒラギノ角ゴシック W4.ttc`), 简 → `.HiraginoSansGBInterface-W3`(`Hiragino Sans GB.ttc`), 한·あ·這 → `.AppleSDGothicNeoI-Regular`(`AppleSDGothicNeo.ttc`).
  - `ja`: あ·這도 `.HiraKakuInterface-W4`.
  - `zh-Hans`·`zh-Hant`: 한자 → `.PingFangUITextSC/TC-Regular`(`/System/Library/PrivateFrameworks/FontServices.framework/Resources/Reserved/PingFangUI.ttc`, 61,473,880 B, fontdb DB에 없음 → 건너뜀), あ → `.CJKSymbolsFallbackSC/TC-Regular`(`CJKSymbolsFallback.ttc`).
- 수정 뒤 실제 체인(1회): UI 7개 family 모두 ⌃⌥⌘⇧ → 시스템 face(SFNS), 検 → W4, 简 → GB, 한·あ·這 → `.AppleSDGothicNeoI-Regular`. medium·semibold는 Apple SD Gothic Neo의 같은 굵기 face(idx 3·5)를 씁니다. 터미널·편집기 체인은 font-stack의 Apple SD Gothic Neo(idx 0) 뒤에 위 face들이 붙습니다.
- 주의: egui `Fonts::has_glyph`는 그 글자를 가진 face가 대체 문자 `◻`도 가진 첫 face이면 거짓을 돌려줍니다(epaint `font.rs` 719~722 TODO). 실제 시스템 UI 체인에서는 `.AppleSDGothicNeoI-Regular`가 `◻`의 주인이라 한·あ·這에 `has_glyph`가 거짓이었지만, charmap으로 보면 그 face가 글자를 갖고 있고 그리기(`glyph_info`)도 그 face를 씁니다. 남긴 검사의 주입 DB에서는 이 경우가 생기지 않았습니다.

## 4. 실패 검사 → 통과 기록

### 4.1 수정 전 (새 검사 3개를 먼저 쓰고 실행)

```
cargo test --quiet --manifest-path .../fix-desktop-2/native/taide-native-app/Cargo.toml --lib --locked --offline --target-dir .../targets/fix-desktop-2 -- 한_버퍼를_함께_쓰고 같은_버퍼에_굵기_tweak만 ja와_ko_로케일의_모든_글자 --test-threads=2
ui_fonts::tests::ui_fonts는_cjk_대체_목록의_일본어_글꼴까지_붙여_ja와_ko_로케일의_모든_글자를_ui_굵기_family마다_글리프로_해석한다 --- FAILED
  left: [(Proportional, "⌃⌥両内単囲壊変対専届属従戻択数既様横歴残満状縦覧説読込遅録閲隠験"), … 7개 family 모두 같음]
ui_fonts::tests::ui_fonts는_터미널이_적재한_가변_cjk_글꼴_파일을_ui_굵기마다_다시_읽지_않고_같은_버퍼에_굵기_tweak만_달리_쓴다 --- FAILED
  assertion failed: shared.iter().all(|data| std::ptr::eq(data.font.as_ptr(), shared[0].font.as_ptr()))
terminal_fonts::tests::terminal_fonts는_같은_글꼴_파일의_보통_굵은_기울임_face가_한_버퍼를_함께_쓰고_예산을_파일당_한_번만_줄인다 --- FAILED
  ["native terminal styled font was refused; using regular weight", "native terminal styled font was refused; using regular weight", …]
test result: FAILED. 0 passed; 3 failed; 0 ignored; 0 measured; 1431 filtered out
```

- 48MiB 3-face TTC는 수정 전 128MiB 예산에서 보통·굵은 face를 넣은 뒤 기울임·굵은기울임 face가 거절되었습니다(face마다 파일 전체를 셈).
- 기준(수정 전 코드, 새 검사 추가 전): `-- fonts font_preview terminal_surface::tests::글꼴 terminal_surface::tests::셀_그리기 application_settings_consumers --skip temp_diagnose` → 22 passed, 0 failed.

### 4.2 중간 (구현 뒤 첫 실행)

같은 3개 필터 → 2 passed, 1 failed. 글자 검사는 일본어 신자체 한자가 모두 해석되고 `⌃`(U+2303)·`⌥`(U+2325)만 남았습니다. 두 글자는 `settings.keymapModifierRequired`(en·ja·ko 공통)의 수식키 기호로 CJK가 아니며, 실제 시스템 UI 체인에서는 시스템 face(SFNS)가 가집니다(3.2절). 저장소에는 이 두 글자를 가진 글꼴이 없고 시스템 face는 `prepare_requested` 경로로 주입할 수 없어, 검사는 이 두 글자를 상수 `SYSTEM_UI_SYMBOLS`로 빼고 이름을 "시스템_ui_글꼴_기호를_뺀_모든_글자"로 바꿨습니다. 수정 전에도 이 두 글자는 해석되지 않았습니다(4.1의 왼쪽 값 첫 두 글자). 글자 집합에 한글과 `検`이 들어 있는지도 단언합니다.

### 4.3 통과 (최종 코드)

| 명령(공통: `--manifest-path .../fix-desktop-2/native/taide-native-app/Cargo.toml --locked --offline --target-dir .../targets/fix-desktop-2`) | 결과 |
| --- | --- |
| `cargo test --quiet ... --lib -- fonts font_preview terminal_surface::tests::글꼴 terminal_surface::tests::셀_그리기 application_settings_consumers string_audit 실제_app_탐색기_행_이름_글자와_아이콘 실제_app_탐색기는_트리_로딩중에도 --test-threads=2` | 33 passed, 0 failed (4.1 기준 22개 필터 + 새 검사 7 + string_audit·실제 App 4) |
| `cargo test --quiet ... --lib -- explorer settings status auxiliary_window problems presentation string_audit project_rail tab_ breadcrumb fonts font_preview terminal_surface markdown font application_settings_consumers --test-threads=2 --skip <휴지통 검사 3개>` | 최종 코드 387 passed, 0 failed(`ordered_fallbacks` 분리 전 코드에서는 386 passed, 차이는 그 뒤 더한 `system_fonts::tests` 1건) |
| `cargo check --quiet ... --all-targets` | 통과, 앱 crate 경고·오류 0(vendor 경고만) |
| `cargo fmt --manifest-path .../taide-native-app/Cargo.toml -- --check` | 통과 |

- 넓은 필터의 수정 전 통과 수는 이 lane에서 따로 재지 않았습니다(수정 전 기록은 4.1의 22개 필터). 앞 QA 9.5절의 같은 필터(`application_settings_consumers` 없음)는 379 passed였고, 이번 필터에 걸리는 새 검사는 7개입니다. 기준 커밋과의 비교는 메인 병합 게이트의 앱 전체 실행으로 확인합니다.
- UI crate(`taide-native-ui`)와 `taide-model`은 바꾸지 않아 remote-web wasm check와 UI crate 검사는 실행하지 않았습니다. 새 사용자 문구는 없습니다(string_audit 통과).
- 앱 lib 실제 App 검사 2개(`실제_app_탐색기_행_이름_글자와_아이콘…`, `실제_app_탐색기는_트리_로딩중에도…`)는 `NativeApplication::new` → `terminal_fonts::load` → `prepare_requested(system DB)` → `cjk_fallbacks`(CoreText 분기) → `set_fonts` 시작 경로를 지납니다. 그 결과를 단언하지는 않습니다.

## 5. 구현

### 5.1 font-memory (`system_fonts.rs`, `terminal_fonts.rs`)

- 공유 저장소: `SHARED_FILES: Mutex<Vec<SharedFile>>`(앱 전체 1개). 열쇠 `FileKey`는 경로·길이·수정 시각·(unix) dev/ino입니다. 처음 읽은 파일 바이트를 `Box::leak`으로 `&'static [u8]`로 만들어 넣고, 같은 열쇠의 다음 적재는 다시 읽지 않고 그 버퍼를 씁니다. 파일이 바뀌면(길이·시각·inode) 새 열쇠로 다시 읽습니다.
- `face_data(database, id, remaining, &Ledger)`: 읽기 보안 검사는 그대로입니다(`O_RDONLY|O_NONBLOCK|O_NOFOLLOW|O_CLOEXEC`, 일반 파일·0이 아닌 크기, face 한도 `FONT_BYTES` 64MiB, 읽는 중 성장 감지 `read` 1바이트, 할당 크기 검사, skrifa index 검사). 결과는 `FontData { font: Cow::Borrowed(공유 버퍼), index, tweak }`입니다. `Source::Binary`(검사 전용)는 예전처럼 face마다 `Owned` 복사입니다.
- 예산 `Ledger`: 한 번의 `prepare_requested`가 터미널·스타일·UI·편집기에 같은 `Ledger`를 넘깁니다. `charge`는 이미 센 공유 버퍼면 0, 처음이면 파일 길이, `Owned`면 capacity를 뺍니다. `face_data`는 이미 센 파일이면 남은 예산과 관계없이 face 한도만 봅니다. UI(64MiB)와 터미널·편집기(128MiB) 예산은 앞 QA대로 나뉘어 있고, 한쪽이 센 파일은 다른 쪽에서 0입니다.
- 누수 상한 `SHARED_FONT_BYTES` 384MiB: 공유 버퍼는 앱이 끝날 때까지 남으므로(epaint가 `'static`만 공유 가능) 사용자가 설정에서 여러 글꼴을 바꿔 가며 고르면 쌓입니다. 상한을 넘는 새 파일은 예전처럼 face마다 `Owned`로 읽고 그 적재가 끝나면 풀립니다. 상한은 수정 전 한 번의 적재가 잡을 수 있던 최대(정의 192MiB + epaint 복사 192MiB)와 같게 두었습니다. 원본(브라우저 글꼴 캐시)에 대응 수치가 없어 작업자가 정했습니다.
- UI CJK 단계: 정확한 굵기 face가 이미 센 파일 안에 있으면(같은 TTC) 비용 0으로 그 face를 쓰고(`is_charged_face`), 아니면 앞 QA대로 같은 family의 가장 가까운 적재 face(`nearest`) → 새 적재입니다. 앞 QA 6절의 "medium·semibold 한글은 가까운 굵기 재사용"은 파일 복사 비용 때문이었으므로, 같은 파일이면 원본 WebKit처럼 AppleSDGothicNeo-Medium·SemiBold를 씁니다.

### 5.2 font-cjk (`system_fonts.rs`, `editor-fonts.rs`, `terminal_fonts.rs`, `ui-fonts.rs`)

- `Families`에 `language`(설정 `language`, 기본 `system`)를 더했습니다. 로케일이 바뀌면 `Loader::update`가 글꼴을 다시 적재합니다(원본은 `lang` 속성이 바뀌면 다시 그림).
- `languages(app, sys_locale::get_locales())` = [앱 로케일(`system`·빈 값이면 없음)] + 사용자 선호 언어 + `ja, ko, zh-Hans, zh-Hant`, 중복 제거.
- `cjk_fallbacks(database, languages)`: DB가 `system_fonts::database()`와 같은 객체이면 macOS에서 `os_fallbacks`(3.2절 방식)로 (PostScript 이름, 파일 경로)를 얻고 `ordered_fallbacks`가 DB에 같은 경로·이름의 face가 있고 face 한도 안인 것만 순서대로 남깁니다(PingFangUI처럼 DB에 없거나 64MiB를 넘으면 건너뛰고 다음 후보). 하나도 없으면(주입 DB, CoreText 결과 없음, macOS 밖) 이름 목록 `CJK_FONT_FALLBACKS`(ko Apple SD Gothic Neo, ja Hiragino Sans, zh-Hans Hiragino Sans GB)를 같은 언어 순서로 씁니다. 이름 목록은 메인 채택 결정 1의 대안 목록을 대체 경로로만 씁니다.
- 체인: 터미널·편집기는 font-stack(`SFMono-Regular, Menlo, Apple SD Gothic Neo`) → generic monospace → CJK 대체 face 순, UI는 시스템 face → `global.css` 이름 → generic → CJK 대체 face 순입니다. 예산이 모자라면 순서상 뒤(낮은 우선 언어)가 먼저 빠집니다.
- face 한도 64MiB는 올리지 않았습니다.

## 6. 실제 앱 경로

- 시작: `main.rs` → `NativeApplication::new`(`application.rs` 303~321, `Families::new(settings)`) → `terminal_fonts::load` → `prepare_requested(system_fonts::database(), …)` → `languages` + `cjk_fallbacks`(CoreText) → 터미널 → `ui_fonts::prepare` → `editor_fonts::prepare` → `egui.set_fonts`.
- 설정·로케일 변경: `domains/terminal_agent.rs` 521 `Families::new(settings)` → `terminal_fonts::Loader::update` → 같은 `prepare_requested` → `context.set_fonts`.
- 남긴 검사 가운데 글자·버퍼·예산 검사는 이 공통 함수 `prepare_requested`를 주입 DB로 지나고, 글자 해석은 `set_fonts`한 egui `Context`의 `Fonts::has_glyph`로 단언합니다. 시작 경로 자체는 시스템 DB가 고정이라 주입 DB로 지날 수 없습니다.

## 7. 원본과 다르게 둔 점·작은 결정

- 원본은 글자마다 OS 대체 글꼴을 고르지만 native는 적재 때 CJK 표본 5글자에 대해 OS가 고른 face만 미리 붙입니다. CJK 밖 문자(아랍·태국 등)의 OS 대체는 이 묶음 범위가 아니라 붙이지 않았습니다.
- 간체·번체 중국어를 우선 언어로 둔 사용자에게 OS가 고르는 PingFangUI는 fontdb DB에 없어 건너뛰고, 간체 전용 글자는 Hiragino Sans GB, 공통 한자는 Hiragino(일본어 자형) 또는 Apple SD Gothic Neo로 그려집니다.
- `has_glyph`가 아니라 실제 그리기 기준으로는 3.2절처럼 모두 해석됩니다.
- `terminal_surface.rs` 테스트의 `Families` 리터럴 2곳에 `language`를 더했습니다(10절).

## 8. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 언어를 일본어로 바꾸고 탭·사이드바·설정·메뉴·Problems를 봄 | 신자체 한자(検·図·設·択 등)와 가나가 네모 없이 보이고, 한자는 일본어 자형(Hiragino) | 자동 검사는 glyph 해석까지. GUI 실행 금지 |
| 탐색기·편집기·터미널에 `简体.txt`·`汉字` 표시 | 네모 없이 보임(Hiragino Sans GB) | 3.2절 |
| 한국어 UI의 medium·semibold 글자(탭 제목·Problems 제목) | Apple SD Gothic Neo의 해당 굵기 | 5.1절 |
| 설정 키맵의 "⌘/⌃/⌥/⇧" 문구 | 네 기호 모두 보임 | 시스템 face(SFNS), 3.2절 |
| `TAIDE_PERF` 없이 같은 조건으로 앱을 켜고 `ps -o rss= -p <pid>` | 2026-12-13 실행의 560MB보다 줄어듦(글꼴 바이트 추정 약 340MB → 111MB) | 31-B4 방법, 3.1절 추정은 epaint `FontFace` 내부 할당을 빼고 셈 |
| 같은 실행 로그 | `native UI font was refused`·`native terminal system font was refused` 경고 없음 | 3.2절 결과가 모두 DB 안·한도 안 |

## 9. 테스트 부채와 남은 범위

- CoreText 호출(`os_fallbacks`): 재현 조건 = macOS 시스템 DB. 생략 이유 = 실제 시스템 글꼴을 읽는 검사는 남기지 않는 규칙. 남은 위험 = OS 판의 가상 대체 글꼴 구조가 바뀌면 결과가 비고 이름 목록으로 내려감(동작은 유지). 실행 시점 = macOS 판 올림 때 임시 진단 재실행.
- epaint `FontFace`의 이름당 내부 할당(harfrust 정보·글리프 캐시): 이름이 28 → 52로 늘었고 크기는 재지 않았습니다. RSS 실측(8절)에서 함께 확인합니다.
- 공유 저장소 누수: 상한 384MiB까지 설정에서 고른 글꼴 파일이 남습니다. 상한을 넘으면 그 뒤 파일은 공유되지 않고 face마다 복사합니다. 실행 시점 = 장시간 세션 soak(31-B4·33).
- 파일 내용이 길이·수정 시각·inode를 바꾸지 않고 바뀌면 공유 버퍼가 옛 내용입니다(fontdb도 경로로 캐시함).
- `⌃⌥`는 주입 DB 검사에서 빠집니다(4.2절). 시스템 face를 주입 DB로 지나는 seam이 없습니다.
- clippy는 이 lane 허용 명령이 아니라 실행하지 않았습니다(메인 병합 게이트).

## 10. 담당 파일 밖 변경과 병합 위험

- `native/taide-native-app/src/terminal_surface.rs` 테스트(`글꼴_로더가_주입한_face로_만든_정의를_set_fonts하면_…`)의 `Families` 리터럴 2곳에 `language: DEFAULT_LANGUAGE.into()` 한 줄씩. `Families`에 앱 로케일을 담아야 결정 3(앱 로케일 언어 우선)과 로케일 변경 재적재가 되고, 구조체 리터럴은 필드 추가 시 컴파일되지 않기 때문입니다. 다른 동작은 바꾸지 않았습니다.
- 앞 QA의 `CJK_FONT_FALLBACKS: [&str; 1]`은 `[(언어, 이름); 3]`이 되었고, 터미널 font-stack 이름은 `MONOSPACE_FALLBACKS`(3개, font-stack.ts 그대로)로 옮겼습니다. `fallback_names()`는 font-stack 이름만 돌려줍니다.
