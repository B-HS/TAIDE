# 시스템 글꼴을 읽다가 앱이 panic 함 (`r39-nsfont-null`)

> 작성일: 2026-12-24 · 기준 커밋 `b72be416` · 브랜치 `fix/system-font-null`
> 전문: `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-39-robust.md`

## 증상

앱 검사가 부하 중에 가끔 `+[NSFont monospacedSystemFontOfSize:weight:]` 의 NULL 반환으로 panic 했습니다. 제품도 시작할 때와 글꼴 설정을 바꿀 때 같은 함수를 부르므로, 같은 일이 생기면 창이 뜨기 전에 앱이 끝납니다.

## 원인

objc2 와 objc2-core-text 가 만든 함수는 AppKit·CoreText 헤더의 "NULL 이 아님" 표시를 믿고, NULL 이 오면 `expect` 로 panic 합니다. 같은 모양의 호출이 세 파일에 있었습니다.

| 자리 | 호출 | 고치기 전에 NULL 이 오면 |
| --- | --- | --- |
| `ui-fonts.rs` `system_face` | `NSFont` 시스템 글꼴 두 가지 | 시작 실패 |
| `system_fonts.rs` `os_fallbacks` | `NSFont` 시스템 글꼴, `CTFontCreateForStringWithLanguage`, `CTFontCopyPostScriptName` | 시작 실패 |
| `emoji-system.rs` | `CTFontCreateWithName`, `CTFontCreateForString`, `CTFontCopyPostScriptName` | 프레임을 그리는 중에 앱이 끝남. egui plugin 의 `output_hook` 에서 부르므로 영역별 오류 경계 밖 |

## 해결

- `src/nullable-fonts.rs` 를 만들어 위 호출을 모두 `Option` 으로 받습니다. 세 파일은 이 모듈만 씁니다.
- UI 글꼴: NULL 이면 원래 있던 글꼴 이름 목록(`UI_FONT_STACK`, `CODE_FONT_STACK`)으로 넘어가고 기존 경고를 남깁니다. 결과를 저장하지 않으므로 다음 실행이나 다음 글꼴 적재에서는 시스템 글꼴로 돌아옵니다.
- 한중일 대체 글꼴: 시스템 글꼴이 없으면 이름 목록(`CJK_FONT_FALLBACKS`)으로, 글자 하나만 실패하면 그 글자만 건너뜁니다.
- 이모지: 그 프레임에는 그림을 얹지 않고, 실패를 보관하지 않으므로 다음 프레임에 다시 시도합니다.

## 검증

- `nullable_fonts::tests::여러_thread가_동시에_시스템_글꼴을_요청해도_panic하지_않는다`(16개 thread, 3,200회)
- `nullable_fonts::tests::이름과_글자로_찾은_글꼴은_coretext가_고른_글꼴의_이름을_돌려준다`
- 시스템 글꼴이 없을 때의 대체 경로는 기존 검사 `ui_fonts는_시스템_글꼴_적재가_실패해도_ui_굵기_family마다_한글을_cjk_대체_글꼴로_그린다` 가 지킵니다.
- 빌드와 검사는 PR 의 macOS CI 로 돌렸습니다. 이 작업 환경은 Linux 라 로컬에서 실행하지 않았습니다.

## 남은 위험

- NULL 이 오는 이유는 확인하지 못했습니다(미재현). 부하 때문인지 여러 thread 의 동시 호출 때문인지 가리지 않았고, 그래서 호출을 한 줄로 세우는 변경은 넣지 않았습니다.
- NULL 이 온 실행에서는 앱을 다시 켜거나 글꼴 설정을 바꿀 때까지 시스템 글꼴 대신 목록의 글꼴로 보입니다.
