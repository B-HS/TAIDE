# 미래 version 데이터 파일의 읽기·저장 정책은 원본과 같게 유지

> 최종 갱신일: 2026-12-03 · 메인 채택(2026-12-03 `/goal` 지시에 따른 자동 결정: 확장할 여지가 없으면 원본 기능 그대로)

## 배경

31-B7(데이터·rollback 호환) lane이 공용 crate의 미래 version 파일 처리 경로를 검사로 고정하면서 정책 결정을 올렸습니다(`docs/quality-assurance/2026-12-03-native-gate-b7-data-compat.md` 7절). 전환 계약 3.1절에는 "미래 버전을 조용히 downgrade하지 않음"이 있습니다.

지금 동작(Tauri v0.3.0과 native가 같은 공용 crate를 씀):

- 모르는 필드만 더해진 미래 version 파일: 읽을 때 다시 쓰지 않습니다.
- settings가 지금 구조체로 파싱되지 않음: `.bak`으로 옮기고 version 1 기본값을 다시 씁니다(경고 없음).
- settings가 파싱되지만 값이 정리됨: 모르는 필드를 뺀 값으로 다시 씁니다.
- session·project가 파싱되지 않음: `.bak`으로 옮기고 경고와 함께 기본값으로 시작합니다.
- layout이 파싱되지 않음: 메모리의 기본 layout으로 대신하고, 사용자가 그 프로젝트 layout을 바꾸면 version 2로 덮어씁니다.

## 결정

1. 공용 crate의 위 정책을 그대로 둡니다. native만 다르게 만들지 않습니다.
2. 이 정책은 `crates/taide-runtime/tests/native_data_compat.rs`의 검사 5개가 고정합니다. 정책을 바꾸면 이 검사가 실패하므로 그때 함께 고칩니다.
3. schema version을 올리는 변경은 첫 검사(상수가 v0.3.0과 같은지)가 실패로 알립니다. 그때 rollback 절차와 이 정책을 다시 정합니다.

## 이유

- native와 Tauri가 같은 schema 상수를 쓰므로 native → v0.3.0 rollback 경로에는 미래 version 파일이 생기지 않습니다. 계약 3.1절이 막으려는 상황이 지금 전환 범위에서는 일어나지 않습니다.
- 정책을 엄격하게 바꾸려면 공용 crate를 고쳐야 하고, 그러면 원본 Tauri 앱의 동작도 바뀝니다. 전환 기준은 원본 재현입니다.
- 손실이 생기는 경로는 모두 `.bak` 백업을 남깁니다(layout 제외, layout은 사용자가 바꾸기 전까지 파일을 그대로 둠).

## 기각된 대안

- 미래 version 파일을 읽기 전용으로 열고 저장을 거부: 사용자에게 보일 새 상태와 문구가 필요합니다(새 기능). schema를 올릴 때 다시 검토합니다.
- native에서만 모르는 필드를 보존: 두 앱의 저장 결과가 달라져 rollback 검사 기준이 둘로 갈립니다.

## 다시 볼 시점

- schema version을 올리는 변경을 만들 때.
- 배치 33 뒤(Tauri 앱이 없어져 "원본과 같게"라는 제약이 풀릴 때).
