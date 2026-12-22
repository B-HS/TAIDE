# rust-native Phase 0 데이터 계약 fixture

v0.3.0 이 저장한 데이터와 IDE 연동 wire 를 지금의 공용 crate 가 그대로 읽는지 확인하는 기준선입니다. `v0.3.0` 으로 되돌아갈 수 있어야 하므로 값을 바꾸지 않습니다.

`ide-mcp-wire-v1.json` 은 `crates/taide-runtime/tests/rust_native_phase0_ide_fixture.rs` 가 현재 IDE protocol API 의 initialize, tools/list, tools/call, 오류·알림 wire 와 비교합니다. 현행 `2025-03-26` 버전의 [MCP lifecycle](https://modelcontextprotocol.io/specification/2025-03-26/basic/lifecycle)·[tools](https://modelcontextprotocol.io/specification/2025-03-26/server/tools) 형식을 기준으로 하며 실제 WebSocket 인증·요청 처리·사용자 파일 동작을 실행하지 않습니다. CLI marker 이름 fixture 와 제거 대기 검사는 `crates/taide-cli/tests/fixtures/wait-marker-v1.txt`·`crates/taide-cli/src/main.rs` 에 있습니다.

`persistence-v1.json` 은 `crates/taide-runtime/tests/rust_native_phase0_persistence_fixture.rs` 가 legacy settings/session/project/layout/hot-exit JSON 을 실제 파서와 독립 임시 저장 경로에서 복원하는 기준선입니다. 파일 자체의 `schemaVersion` 은 fixture 버전이고, 제품에서 별도 버전 필드가 없는 project·hot-exit 파일에 새 버전 필드를 강제하지 않습니다. v1 layout 의 dirty 파일 탭, 과거 settings 키, session 기본 필드와 mirror 의 누락된 disk baseline 을 확인합니다. 사용자 저장 데이터나 실행 중 앱 경로는 읽지 않습니다.

Tauri IPC 목록, 원격 wire, TS 화면 목록 fixture 와 그 검사는 비교 대상인 Tauri·TS 코드와 함께 없앴습니다(2026-12-22).
