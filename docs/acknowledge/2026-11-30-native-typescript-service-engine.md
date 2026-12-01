# TS/JS 내장 언어 서비스 엔진: 시스템 JavaScriptCore

> 최종 갱신일: 2026-12-01 · 대응 커밋: `066e4b35`(ts-service lane, 병합 `cd3effa5`)

## 배경

원본은 Monaco가 번들한 TypeScript 서비스로 TS/JS의 완성·hover·정의·참조·rename·code action·진단을 제공합니다(editor-57, editor-16·32·49의 TS/JS 부분). native에서 같은 결과를 내려면 원본 서비스를 그대로 실행하거나 Rust로 다시 만들어야 했고, 새 의존성 추가는 사용자 허락 항목(P16)이었습니다.

## 결정 (2026-11-30 메인 채택, 사용자 지시 "원본을 확인해 추천안으로 진행")

macOS 시스템 `JavaScriptCore.framework`를 외부 crate 없이 FFI로 연결해, 전용 작업 스레드에서 원본 TypeScript 5.9.3 서비스(Monaco 번들)를 실행합니다. Monaco 어댑터의 변환 부분만 Rust로 옮기고 oracle로 대조합니다.

## 이유

- 새 의존성이 없습니다(바이너리 크기·공급망 부담 없음). 자원은 gzip 2.0MB입니다.
- 원본과 같은 서비스 코드를 실행하므로 결과가 일치합니다.
- 측정(개발 빌드): 엔진 시작 94ms, 첫 진단 908ms, 이후 0.18ms, RSS +141MiB. 근거 `docs/research/2026-11-30-native-typescript-service-jsc-spike.md`.

## 기각된 대안

- QuickJS 등 임베디드 JS 엔진 crate 추가: 새 대형 의존성이고 로컬 registry에 없어 네트워크 설치가 필요했습니다.
- 순수 Rust 범위로 축소(B′안, checker 기능 부재를 비고에 기록): 원본 동작과 달라집니다.

## 남은 것

- 비 macOS는 릴리스 대상 밖입니다(P19).
- 테스트 부채: 교차 문서 참조 App 검사, rename 대상 다른 문서 거절, 큰 TS 파일 연속 입력 지연, 서명 번들에서의 JIT 속도(실기·서명 단계). `docs/PROCESS.md`의 W7-C 줄과 해당 lane QA 문서에 있습니다.
