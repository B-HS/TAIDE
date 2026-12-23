# 2026-12-23 native에서 Rust 타입 힌트가 나오지 않음

## 증상

- Rust 파일을 열면 `let total` 뒤의 `: f64` 같은 힌트가 끝내 나오지 않습니다. 파일이 화면보다 조금 긴 정도면 스크롤해도 나오지 않습니다.
- 실제 rust-analyzer에서만 보입니다. 가짜 서버는 첫 요청에 바로 힌트를 줍니다.

## 원인

세 가지가 겹쳤습니다.

1. 파일을 연 직후에는 서버가 프로젝트를 읽는 중이라 빈 목록을 줍니다. native는 묻는 줄의 범위가 바뀔 때만 다시 물었습니다. 짧은 파일은 스크롤해도 범위가 같습니다. 원본은 스크롤할 때마다 묻습니다.
2. 서버가 준비되면 보내는 `workspace/inlayHint/refresh`를 받겠다고 선언하지 않았습니다. 원본도 선언하지 않습니다.
3. 2번을 고쳐도 나오지 않았습니다. rust-analyzer는 마지막 새로고침 뒤의 요청에 `ContentModified`(-32801, 일하는 동안 상태가 바뀌었다는 뜻)로 답하고 더 알리지 않습니다. native는 이 답을 빈 목록으로 다뤘습니다.

## 해결

- 세로 스크롤이 바뀌면 멈춘 뒤 25ms에 다시 묻습니다.
- `workspace.inlayHint.refreshSupport`를 선언하고, 새로고침이 오면 다시 묻습니다.
- `ContentModified`에는 보이던 힌트를 남기고 간격을 늘려 다섯 번까지 다시 묻습니다.

## 검증

실제 App 검사 3개(가짜 서버의 `--native-inlay-hints-loading`·`-refresh`·`-outdated`), 단위 검사 4개, 실제 rust-analyzer 1.100.0 캡처. QA `2026-12-23-native-lane-fix-desktop-33-lsp-followup.md`.
