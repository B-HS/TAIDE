# release.yml 의 Tauri build job 이 sidecar 복사 단계에서 실패

## 대상

- `.github/workflows/release.yml` 의 `build` job(`bun run tauri build`)
- `tauri-build` 2.6.3 의 sidecar 복사(`src/lib.rs` 80행, 대상 경로 계산 537~543행)
- `src-tauri/tauri.bundle.conf.json` 의 `externalBin: ["binaries/taide-cli"]`

## 증상

2026-12-04 의 `workflow_dispatch` 실행 3회(47359928170, 47360644660, 47365104201)에서 `build` job 이 모두 실패했습니다. 로그를 읽은 것은 마지막 실행 하나입니다.

```
tauri-build-2.6.3/src/lib.rs:80:30:
called `Result::unwrap()` on an `Err` value: Os { code: 1, kind: PermissionDenied, message: "Operation not permitted" }
```

같은 실행의 `native` job 은 Developer ID 서명, 공증(`status: Accepted`), staple 까지 성공했습니다. 서명·공증 설정의 문제가 아닙니다.

## 원인 (소스와 로그로 추정, 재현하지 않음)

1. `tauri-build` 는 `OUT_DIR` 의 세 단계 위를 산출물 폴더로 보고 그 아래에 `taide-cli` 를 복사합니다. 이미 있으면 먼저 `fs::remove_file` 로 지웁니다.
2. cargo 1.100 은 `OUT_DIR` 이 `target/release/build/taide/<hash>/out` 입니다(로그의 실행 파일 경로로 확인). 예전 배치보다 한 단계 깊어, 세 단계 위가 `target/release` 가 아니라 `target/release/build` 가 됩니다.
3. 그 자리의 `taide-cli` 는 앞서 `cli:sidecar` 가 빌드한 crate 의 빌드 폴더입니다. macOS 에서 폴더에 `remove_file` 을 부르면 "Operation not permitted" 가 납니다.

마지막으로 성공한 `v0.3.0`(2026-09-29, run 36550614766)은 rustc 1.98.1 이었고 실패한 실행은 1.100.1 입니다. workflow 는 `dtolnay/rust-toolchain@stable` 이라 버전이 고정돼 있지 않습니다.

## 영향

`release` job 이 `build` 의 성공을 요구하므로, 고치기 전에는 태그를 올려도 release 가 만들어지지 않을 것으로 봅니다. native 앱의 빌드·서명·공증은 영향을 받지 않습니다.

## 해결 (아직 하지 않음, release 확인 단계에서 진행)

- 갱신(2026-12-22, 사용자 결정): 출시 전에 TS·Tauri 코드를 제거하므로 `build` job 도 함께 없어집니다. 고치지 않습니다. 그 전에 Tauri dmg 가 필요해지면 아래 순서로 고칩니다.
- 갱신(2026-12-22 15:15): `build` job 을 없앤 뒤의 `workflow_dispatch` 실행(run 50985973799, `14f35cd2`)이 통과했습니다. release 를 막던 실패는 해소됐고 원인 추정은 재현하지 않은 채 닫습니다. 아래 순서는 쓰지 않은 안입니다.
- 로컬에서 `bun run tauri build` 로 재현해 추정을 확정합니다.
- 후보 1: `tauri-build` 가 새 배치를 다루는 버전이 있으면 올립니다(Cargo.lock 변경이라 사용자 허락 필요).
- 후보 2: Tauri `build` job 의 Rust 만 성공했던 버전으로 고정합니다(`release.yml` 한 곳. 배치 33 에서 Tauri 를 지우면 함께 없어짐).
