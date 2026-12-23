# 2026-12-23 native에서 화살표 함수의 정의로 이동이 항상 실패함

## 증상

- `export const formatDate = (date: Date) => …`를 쓰는 곳에서 F12, ⌘+클릭, peek을 하면 항상 "No definition found for 'formatDate'"가 나옵니다. ⌘를 누른 채 가리켜도 밑줄과 미리보기가 없습니다.
- 실제 vtsls 서버에서만 보입니다. 가짜 서버를 쓰는 검사는 모두 통과했습니다.

## 원인

vtsls는 `LocationLink`에 이름(`targetSelectionRange` 0:13~0:23)과 함수 본문(`targetRange` 0:26~0:73)을 따로 보냅니다. native의 `Target::is_valid`는 이름이 본문 안에 있어야 한다고 검사했고, 어긋난 결과를 모두 버렸습니다. 버리는 자리는 `Locations::new`, `update_ranges`, 서버 응답 처리(`lsp-symbol-locations.rs`), 다른 파일 열기(`symbol-location-host.rs`), 서버 명령(`lsp-editor-code-actions.rs`)이었습니다.

LSP 규격은 이름이 본문 안에 있어야 한다고 적지만 Monaco는 검사하지 않습니다(`languages.js` 300 `isLocationLink`는 범위의 모양만 봄).

## 기존 검사가 못 잡은 이유

가짜 서버가 늘 규격에 맞는 범위를 보냈고, 단위 검사는 어긋난 범위를 거절하는 것을 맞는 동작으로 고정하고 있었습니다.

## 해결

- `is_valid`를 없앴습니다. 두 범위는 Monaco가 쓰는 곳에 그대로 씁니다. 정렬·중복 제거·미리보기 글은 본문 범위, 이동·강조·가까운 결과 고르기·peek 강조는 이름 범위입니다.
- 시작이 끝보다 뒤인 범위는 Monaco `Range` 생성자처럼 맞바꿉니다.
- ⌘ 밑줄은 Monaco처럼 첫 결과의 `originSelectionRange`를 쓰고, 없을 때만 포인터 아래 단어를 씁니다.

## 검증

editor crate 검사 3개, 실제 App 검사 3개(가짜 서버의 새 방식 `--native-locations-detached`), 실제 vtsls로 F12와 peek. 명령과 결과는 QA `2026-12-23-native-lane-fix-desktop-33-core.md`에 있습니다.
