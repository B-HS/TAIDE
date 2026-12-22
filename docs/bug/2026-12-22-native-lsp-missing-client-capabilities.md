# 2026-12-22 native 앱에서 TypeScript 문제가 하나도 나오지 않음(LSP 능력 선언 누락)

## 증상

- 오류가 있는 `.ts` 파일을 열어도 빨간 밑줄, Problems 목록, 상태바 문제 수가 모두 0입니다. 60초를 기다려도 같습니다. 원본 앱은 같은 파일에서 오류 1건과 힌트 1건을 냅니다.
- 언어 서버는 정상으로 붙어 있습니다(상태바 `LSP 1/1`, 심볼·접기·semantic token은 동작).

## 원인

native의 `initialize` 요청이 `textDocument.publishDiagnostics`를 선언하지 않았습니다. vtsls는 이 능력이 없는 클라이언트에는 진단을 만들지도 보내지도 않습니다. 원본 `initialize-params.ts`와 비교하니 빠진 능력이 모두 7개였습니다: `experimental.commands`, `workspace.executeCommand`, `workspaceEdit.resourceOperations`·`failureHandling`, `textDocument.rangeFormatting`·`onTypeFormatting`·`publishDiagnostics`.

선언만 더하면 가려져 있던 결함 네 가지가 드러납니다. 모두 진단이나 서버 요청을 처리하는 쪽입니다.

1. 진단 알림 하나가 엄격한 검사(null 선택 필드, 뒤집힌 범위, 읽을 수 없는 URI 등)에 걸리면 `MalformedResponse`로 세션이 끊겼습니다.
2. 처리되지 않은 알림이 256개를 넘으면 세션이 끊겼습니다. 프로젝트 전체 진단을 한꺼번에 보내는 서버가 해당합니다.
3. 버전이 문서의 현재 버전과 다르거나 앱의 revision이 한 글자라도 앞서면 진단을 버렸습니다. 내용이 같으면 진단을 다시 보내지 않는 서버에서는 버린 진단이 끝까지 나타나지 않고, 버린 빈 목록은 옛 오류를 남깁니다.
4. 선언하지 않은 능력이 하나라도 섞인 `client/registerCapability`는 묶음 전체를 오류로 거절했습니다. 함께 온 completion 등록까지 사라지고, 오류 응답을 처리하지 않는 서버는 종료될 수 있습니다.

## 기존 검사가 못 잡은 이유

- 가짜 서버(`examples/native-lsp-mock.rs`)가 클라이언트 능력을 보지 않고 진단을 보냈습니다.
- 원본의 능력 목록과 native의 능력 목록을 비교하는 검사가 없었습니다.
- 가짜 서버가 보내는 진단은 항상 현재 버전이고 모양이 완전하며 한두 건뿐이었습니다.

## 해결

- `APP/lsp.rs` `client_capabilities`에 원본과 같은 능력을 모두 선언했습니다.
- `CR/taide-lsp/src/native/protocol.rs`: 진단은 항목별로 읽습니다. null 필드는 없는 것으로, 뒤집힌 범위는 시작 위치로 다루고, 범위나 메시지가 없는 항목만 버립니다. 읽을 수 없는 알림은 세션을 끊지 않고 무시합니다. `workspace/configuration`은 항목 모양과 관계없이 항목 수만큼 null로 답합니다.
- `CR/taide-lsp/src/native/registration.rs`: 선언하지 않은 등록과 모르는 해제는 받고 무시하며, 함께 온 선언한 등록은 반영합니다.
- `APP/lsp.rs`: 받는 메시지 대기 수를 65,536개로 늘렸습니다. 전체 바이트 상한 64 MiB는 그대로입니다. 진단은 버전과 revision을 비교하지 않고 현재 본문에 붙입니다(원본과 같음).
- 가짜 서버는 `publishDiagnostics`를 선언한 클라이언트에만 진단을 보내고, 렌즈·파일 이름 변경도 능력을 보고 만듭니다.

## 검증

- 원본 능력 표 `tests/fixtures/lsp-client-capabilities.json`(원본 함수를 실행해 생성)과 native의 선언을 비교하는 검사 2개, 실제 App 검사 5개, crate 검사 5개를 추가했습니다.
- 실제 vtsls로 표본 `src/index.ts`를 열어 원본과 같은 오류 1건·힌트 1건을 확인했습니다.
- 명령과 결과 수는 QA `2026-12-22-native-lane-fix-desktop-25-client-capabilities.md`에 있습니다.

## 남은 위험

- 실제 rust-analyzer는 이 기기에서 바로 종료돼 확인하지 못했습니다. 렌즈와 Rust 진단은 가짜 서버로만 검사했습니다.
- 서버가 경로의 `[`·`]`를 인코딩하지 않고 보내면 그 URI를 읽지 못해 해당 파일의 진단이 표시되지 않습니다. 세션은 유지됩니다.
