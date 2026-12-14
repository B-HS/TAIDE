# 2026-12-14 native 시작 직후 메모리 순간 최대 (시스템 글꼴 전체 읽기)

## 증상

macOS에서 native 앱을 띄운 직후 메모리 순간 최대가 1.2~1.3G까지 오르고 30초 뒤 footprint 약 211M로 내려옴. vmmap에 해제된 큰 블록(`MALLOC_LARGE (empty)`)이 수백 MB 잡혔다가 풀림. 글꼴 버퍼 공유(fix-desktop-2) 전후 같음.

## 원인

`system_fonts::database()`가 시작 때 fontdb `load_system_fonts()`로 글꼴 DB를 만들었고, 이 빌드의 fontdb(0.24, `memmap` feature 꺼짐)는 face 정보를 뽑으려고 글꼴 파일마다 `std::fs::read`로 통째로 읽었다가 버림. 이 기기에서 522개 파일 2,199,854,972 B가 약 0.17초 동안 큰 블록 할당·해제를 지났고(Rust 할당기 기준 동시 최대 192,434,744 B, `Apple Color Emoji.ttc`), macOS 할당기가 해제한 큰 블록을 잡아 두면서 RSS 순간 최대가 커짐(앱 실측 연결은 메인 확인 대기).

## 해결

macOS에서 DB를 fontdb와 같은 디렉터리·순회 규칙으로 직접 만들되, 파일마다 face 디렉터리와 `name`·`OS/2`·`post` 표 범위만 읽어 face 하나짜리 작은 sfnt를 fontdb 자신으로 해석하고 출처를 원래 파일·face index로 바꿔 넣음. 할당 합 5,385,341 B, 동시 최대 361,119 B, face 목록 동일(이 세 값은 지운 임시 진단 1회이고 남긴 검사는 fixture 글꼴만 덮음). 새 의존 없음. 상태: 코드 원인 수정, 증상 해소는 메인 실측 전까지 미확인(partial, QA 13.1).

- 코드: `native/taide-native-app/src/system_fonts.rs`(`scan` 모듈)
- 검사: 앱 lib `ui_fonts::tests::ui_fonts는_시작_글꼴_db를_만들_때_…`, `system_fonts::tests::system_fonts는_시작_글꼴_스캔이_fontdb_디렉터리_적재와_같은_face를_…`
- QA: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-3-memory.md`
- 남은 것: 설정 글꼴 목록(`crates/taide-font`)의 같은 전체 읽기(시작 경로 밖), 실제 앱 순간 최대 재측정(메인)
