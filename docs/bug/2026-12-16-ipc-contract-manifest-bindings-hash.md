# IPC 계약 manifest 의 생성 바인딩 해시가 AI provider 추가 뒤 갱신되지 않음 (2026-12-16)

## 증상

- CI `rust` job 이 `77440f98`(run 49577297328, 2026-12-16 00:32 push)에서 실패했습니다. 그 앞 push 들에서는 `rust` 가 통과했습니다.
- 실패한 검사: `src-tauri/tests/rust_native_phase0_contract.rs:479` `bindings_해시와_command_이름이_현재_파일과_일치한다`.
- 메시지: `bindings.ts 전체 바이트 SHA-256 이 manifest 와 다릅니다 — command 입력·출력 DTO 나 event payload 가 드리프트했습니다`. 왼쪽(manifest) `f874269e…975a`, 오른쪽(실제 파일) `9e8cc2ff…95bc`.
- CI 는 `cargo test --workspace` 를 `--no-fail-fast` 없이 돌리므로 이 검사 binary 뒤의 검사들은 CI 에서 실행되지 않았습니다.

## 재현

`f24db059` 이후의 작업 트리에서 `cargo test --locked --offline -p taide --test rust_native_phase0_contract` 를 실행하면 같은 메시지로 1건 실패합니다(부하나 시점과 무관한 결정적 실패).

## 원인

- `ai-providers` lane(병합 `f24db059`)이 `AiProviderId` 와 `AiTokenStatus` 를 바꾸면서 생성 바인딩 `src/shared/api/bindings.ts` 가 바뀌었습니다(사용자 지시에 따른 의도한 변경).
- 계약 manifest `src-tauri/tests/fixtures/rust-native/ipc-contract-manifest.json` 의 `generatedBindings.sha256` 은 바인딩 파일 전체 바이트의 해시를 적어 두는 값이고, 바인딩을 의도적으로 바꾸면 함께 갱신해야 합니다(이전 갱신 예: `5c684ab1`, `d7645c83`). lane 지시문에 이 manifest 가 없었고 작업자도 갱신하지 않았습니다.
- 병합 뒤 메인의 루트 workspace 검사가 `-p taide-ai … -p taide-runtime` 과 `-p taide` 의 AI 관련 통합 검사 4개만 돌려 이 계약 검사를 실행하지 않았습니다. `docs/GUIDE.md` 4.5절은 `crates/`·`src-tauri/` 변경에 `cargo test --workspace` 를 요구합니다.

## 해결

- manifest 의 `generatedBindings.sha256` 을 실제 값으로 갱신했습니다(`shasum -a 256 src/shared/api/bindings.ts` → `9e8cc2ff85ec41c2c1ea25632ef30b08a1f6827e842561adfb5ba6288f4a95bc`, CI 메시지의 오른쪽 값과 같음). 바인딩의 command 이름과 event wire 이름은 바뀌지 않아 manifest 의 다른 항목은 그대로입니다.
- 메인이 직접 고쳤습니다. 병합된 생성 파일의 해시를 도구로 계산해 옮기는 기계적인 병합 뒤 정리이고, 정지된 lane 4개의 기준 커밋이 모두 `ai-providers` 병합 전이라 lane 안에서는 고칠 수 없기 때문입니다.
- `docs/HANDOFF.md` 7절의 루트 workspace 검사 목록을 `cargo test --workspace --no-fail-fast --locked --offline` 으로 고쳤습니다.

## 검증

- `cargo test --locked --offline -p taide --test rust_native_phase0_contract`: 7 통과, 실패 0.
- `cargo test --workspace --no-fail-fast --locked --offline`: 종료 코드 0, 검사 binary 197개 모두 ok, 2608 통과, 실패 0(로그 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/root-workspace-test-1216b.log`).
- CI `rust` job 의 결과는 이 수정을 담은 push 뒤에 확인합니다.

## 남은 위험

- 공용 타입을 바꾸는 lane 의 지시문에 이 manifest 갱신이 빠지면 같은 실패가 다시 납니다. 생성 바인딩이 바뀌는 lane 의 지시문에는 "bindings.ts 가 바뀌면 계약 manifest 의 해시를 갱신하고 `-p taide --test rust_native_phase0_contract` 를 실행한다"를 넣습니다.
