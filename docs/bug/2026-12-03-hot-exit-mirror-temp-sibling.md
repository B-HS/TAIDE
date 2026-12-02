# hot-exit mirror 목록·정리가 쓰는 중인 임시 파일을 mirror로 읽어 실패함

> 발견일: 2026-12-03 · 대상: `crates/taide-file/src/service.rs`(`list_mirrors`, `prune_mirrors`, `list_untitled_mirrors`, `prune_untitled_mirrors`) · 영향: Tauri 앱과 native 앱 공통(공용 crate)

## 증상

병합 게이트(`/Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-1203e`, 다른 lane이 빌드하는 부하 중)에서 앱 검사 `editor_boundary_tests::실제_app은_루트_panic을_창_전체_fallback으로_바꾸고_그_frame_입력_편집을_hot_exit_mirror로_저장하며_재시도로_창을_다시_적재한다`가 한 번 실패했습니다.

```
panicked at src/domains/../application-editor-boundary-tests.rs:227:10:
called `Result::unwrap()` on an `Err` value: Internal("EOF while parsing a value at line 1 column 0")
```

단독으로 세 번 다시 실행하면 모두 통과했습니다.

## 원인

- mirror 쓰기는 `persist::write_json` → `write_atomic`이라, 같은 폴더에 임시 파일 `.<이름>.<uuid>.tmp`를 만든 뒤 rename합니다.
- mirror 폴더를 도는 네 함수는 폴더의 모든 일반 파일을 `persist::read_json`으로 읽었습니다. 다른 thread가 mirror를 쓰는 순간에 돌면 아직 비어 있거나 덜 쓰인 임시 파일을 읽어 JSON 오류가 나고, `?`가 함수 전체를 실패시킵니다.
- 검사는 호스트 worker가 mirror를 쓰는 동안 `list_mirrors`를 반복해 불렀고, 부하로 쓰기 구간이 길어지면서 그 순간에 걸렸습니다.

제품에서의 뜻:

- 쓰기 도중 앱이 죽어 임시 파일이 남으면, 다음 실행의 `list_mirrors`가 그 프로젝트의 초안 목록 전체를 오류로 돌려줍니다. 복구할 수 있는 다른 초안까지 읽지 못합니다.
- `prune_*`는 다 쓰였지만 아직 rename 전인 임시 파일을 "유지 대상이 아님"으로 보고 지울 수 있었습니다. 그러면 진행 중인 쓰기의 rename이 실패합니다.

원본 TS 앱도 같은 공용 함수를 쓰므로 같은 결함이 있습니다. 원본 결함은 재현 대상이 아니므로 고쳤습니다.

## 해결

- `is_mirror_entry`를 더해 네 함수가 일반 파일이면서 `persist::is_temp_sibling`이 아닌 항목만 읽게 했습니다. `is_temp_sibling`은 파일 감시가 같은 임시 파일을 걸러 내는 데 이미 쓰는 판별입니다.
- 남은 임시 파일은 지우지 않습니다. 진행 중인 쓰기와 죽은 쓰기의 잔여물을 구별할 수 없기 때문입니다.

## 검증

- 재현 검사 `service::tests::쓰는_중인_임시_파일이_있어도_미러_목록과_정리는_실패하지_않고_그_파일을_건드리지_않는다`: 파일 mirror와 untitled mirror 옆에 빈 임시 파일을 하나씩 두고 목록 2종과 정리 2종을 부릅니다. 수정 전에는 `list: Internal("EOF while parsing a value at line 1 column 0")`로 실패(게이트와 같은 오류), 수정 뒤 통과.
- `cargo test -p taide-file`: 64개 통과, 실패 0.

## 남은 것

- 죽은 쓰기가 남긴 임시 파일은 폴더에 계속 남습니다(mirror 하나 크기). 일정 시간이 지난 임시 파일을 정리하는 일은 하지 않았습니다. 필요해지는 시점: 임시 파일 누적이 실제로 관찰될 때.
