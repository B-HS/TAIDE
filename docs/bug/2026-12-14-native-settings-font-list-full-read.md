# 설정 글꼴 목록을 처음 요청할 때 시스템 글꼴 파일 전체를 다시 읽는다

- 날짜: 2026-12-14
- 분류: 제품 결함(메모리 일시 증가)
- 처음 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-3-memory.md` 2절 후보 4, 11절
- 수정 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-5-settings.md` 4절

## 증상

설정의 Editor·Terminal 글꼴 picker가 목록을 처음 요청하면, 앱 포트 기본값 `taide_font::service::list_families`가 새 fontdb `Database`에 `load_system_fonts`를 불러 macOS 글꼴 파일 522개를 파일마다 통째로 읽고 버립니다. 이 기기 측정(1회, 실제 시스템 글꼴을 읽은 실행이라 저장소 검사로 재현되지 않음): 할당 합 2,200,952,600 B, 동시 최대 192,434,744 B(`Apple Color Emoji.ttc`). 앱은 이미 시작 때 같은 face 목록의 DB(`system_fonts::database()`, 메타데이터 표만 읽음)를 갖고 있습니다.

## 원인

`native/taide-native-app/src/settings-ports.rs`의 `Ports::default().font_families`가 Tauri와 함께 쓰는 공용 crate의 함수를 그대로 썼습니다. 그 crate는 앱의 시작 DB를 모르고 자기 DB를 따로 만듭니다(`crates/taide-font/src/service.rs` 20~28행).

## 해결

메인 채택 결정 (가)안: 앱 포트가 `settings_ports::font_families(&system_fonts::database())`로 같은 규칙(`crates/taide-font/src/service.rs` 34~48행: 모든 face의 모든 family 이름, `BTreeMap` 바이트 순 정렬과 중복 제거, 같은 이름의 face 하나라도 고정폭이면 고정폭)을 시작 DB에 적용합니다. 공용 crate는 바꾸지 않았습니다.

## 검증

- 앱 lib `settings_ports::tests::설정_글꼴_목록은_넘겨받은_글꼴_db의_face에서_만들고_글꼴_파일을_다시_읽지_않는다`(리뷰 반영 때 이름에서 "시작 때 만든"을 뺌. 검사는 자기가 만든 fixture DB를 넘길 뿐 시작 DB를 단언하지 않음): 고치기 전 `font list allocated 2200952600 bytes and held 192434744 bytes at once`로 실패, 고친 뒤 통과. 이 고치기 전 수치는 예전 구현이 DB 인자를 무시하고 실제 시스템 글꼴을 읽은 1회 실행 값입니다. 남긴 검사가 지금 보이는 것은 fixture 글꼴 2개(각 1MiB 초과)의 DB로 목록을 만들 때 할당이 1MiB 이하라는 것뿐입니다.
- 임시 진단 1회(지움, 저장소 검사로 재현되지 않음, 검사 통과 수와 같은 등급의 근거가 아님): 실제 시스템에서 새 포트와 `taide_font` 목록이 같음(family 678개, 고정폭 13개), 목록 요청 할당 81,228 B·동시 최대 61,615 B.
- 남은 검사 공백: `Ports::default()`가 `system_fonts::database()`를 넘기는 배선을 지키는 저장소 검사가 없습니다(실제 시스템 글꼴을 읽어야 해 남기지 않음). QA 8절 테스트 부채.
