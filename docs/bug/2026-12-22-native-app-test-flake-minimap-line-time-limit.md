# 앱 검사 minimap section header 가 과부하에서 TextMate 줄당 시간 제한에 걸려 문자열 안 mark 를 header 로 봄

> 작성일: 2026-12-22 · lane `fix-desktop-23` flaky-tests 묶음 · QA `docs/quality-assurance/2026-12-22-native-lane-fix-desktop-23-flaky-tests.md` 4절 · 앞선 진단 `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-overload.md` 4.1절(d4-overload-minimap)

## 대상 파일

- 검사: `native/taide-native-app/src/application-minimap-tests.rs` `실제_app_ts_파일의_mark와_region은_미니맵_section_header로_그리고_문자열_안_mark는_숨긴다`
- 검사 전용 도우미: `native/taide-native-app/src/editor-syntax-tests.rs` `EditorSyntax::restart_without_line_time_limit`
- 제품(바꾸지 않음): `native/taide-native-syntax/src/textmate-tokenizer.rs` `DEFAULT_LINE_TIME_LIMIT_MILLIS = 500`

## 증상

- 앱 lib 전체를 16-thread·저우선순위처럼 과부하로 돌리면 가끔 `assert_eq!(names(&texts), vec!["Foo", "Bar"])` 가 `left: ["X\";", "Bar"]` 로 실패했습니다(fix-desktop-4 overload QA 6.1절, fix-desktop-21 apply-rest QA 4·10.4절). 단독 실행과 보통 4-thread 에서는 통과했습니다.

## 재현

- 앱의 TextMate 줄당 시간 제한을 1 ms 로 주입하면(임시, 지움) 같은 메시지 `["X\";", "Bar"] != ["Foo", "Bar"]` 로 실패하고, 제한이 없으면 통과합니다.
- 갱신(2026-12-22, 원래 기기): 제품 코드를 건드리지 않고 `restart_without_line_time_limit` 의 제한만 임시로 `NonZeroU64::new(1)` 로 바꿔 다시 실행해 `left: ["X\";", "Bar"] right: ["Foo", "Bar"]` 실패를 얻었고, `None` 으로 되돌려 통과했습니다(QA 11.2절).

## 원인

- 제품의 TextMate 토크나이저는 원본 `@shikijs/monaco`(`tokenizeTimeLimit = 500`)와 같이 줄 하나의 토큰화가 500 ms 를 넘으면 멈추고 멈춘 지점 상태를 다음 줄에 넘깁니다. 과부하에서 첫 줄 `// MARK: - Foo` 의 토큰화가 이 제한에 걸리면 둘째 줄 `const a = "MARK: X";` 전체가 주석으로 분류되어, 문자열 안 `MARK: X` 가 section header `X";` 로 잡힙니다.
- 검사는 "첫 줄 토큰화가 500 ms 안에 끝난다"는 실행 속도에 기대고 있었습니다(검사 결함). 제품 동작은 원본과 같습니다.

## 해결

- 제품의 시간 제한은 그대로 두었습니다.
- 이 검사만 첫 프레임 전에 앱의 `editor_state.editor_syntax` 를 줄당 시간 제한이 없는 토큰화 worker 로 다시 시작합니다(`restart_without_line_time_limit`: 문서·theme 이 없음을 단언, 같은 감독자·같은 worker 이름으로 새 worker 를 띄우고 기존 worker 를 끊은 뒤 `TokenizerLimits { line_time_limit_millis: None, ..default }` 의 pipeline 으로 바꿈). 다른 제한 값은 기본값입니다.
- 같은 1 ms 주입에서 고친 검사가 통과합니다. 대기 제한 시간·단언은 바꾸지 않았습니다.

## 남은 위험

- 시간 제한에 걸린 줄 다음 줄이 주석으로 분류되는 제품 동작은 원본과 같은 동작이라 고치지 않았고, 이 동작을 직접 보는 앱 검사는 없습니다.
- overload QA 4.1절의 같은 원인 후보 `unicode_links_tests::실제_app_보이지_않는_문자는_테두리로_강조하고_주석_안은_숨기며_disable_명령으로_끈다` 는 이번 묶음에서 확인하지 않았습니다(내장 TS hover 지연일 수도 있음).
