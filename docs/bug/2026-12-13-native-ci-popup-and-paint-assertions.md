# CI에서만 실패한 앱 검사 두 건의 원인(팝업 단언, 첫 페인트 단언)

- 날짜: 2026-12-13
- 관련 finding: ci-release-4, test-quality-7, moved-code-4, moved-code-5 (`docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-ci.md`)
- 처음 관찰: `docs/quality-assurance/2026-12-04-native-ci-native-job-first-run.md` 7절(CI run 47336693151, 1-thread 재시도에서도 실패)
- 수정 기록: `docs/quality-assurance/2026-12-13-native-lane-fix-desktop-ci.md`

## 1. `실제_app_window_reload…`: `egui::Popup::is_id_open(RELOAD_TOAST)`가 false

### 증상

CI에서 reload 전 사전 단언 `is_id_open(RELOAD_TOAST)`가 false였습니다. 로컬 게이트에서는 통과했습니다.

### 원인

검사는 `egui::Popup::open_id`로 팝업 상태만 메모리에 넣고, 그 id로 팝업을 그리는 위젯은 없었습니다. egui 0.36 `Memory::end_pass`(`native/vendor/egui-input/src/memory/mod.rs` 824~837행)는 그 pass에서 아무도 `keep_popup_open`을 부르지 않은 팝업을 지웁니다. `open_id`로 만든 팝업은 `open_this_frame = true`로 시작하므로 첫 pass 끝에는 남고 두 번째 pass 끝에 지워집니다. 그래서 단언 결과는 그 프레임의 pass 수에 달려 있었습니다.

- pass 1회: 팝업이 남아 단언 통과(로컬)
- pass 2회(`request_discard`가 있는 프레임): 팝업이 지워져 단언 실패(CI)

### 로컬 재현(결정적)

같은 검사에서 `open_id`를 error boundary 주입(`inject_panic(StatusBar)`) 직전으로 옮기면, panic을 잡은 경계가 `request_discard`를 불러(`native/taide-native-ui/src/error-boundary.rs` 211행) 그 프레임이 2 pass가 됩니다. 이때 `num_completed_passes == 2`이고 `is_id_open(RELOAD_TOAST)`가 false로 실패합니다(QA 문서 3.2절에 출력).

### CI에서 2 pass가 된 이유(가설, CI에서 확인하지 못함)

검사 프레임에서 오류 toast가 처음 나타납니다. `taide-native-ui/src/toast.rs` 1020~1022행은 "동작 줄이기"가 켜져 있으면 toast 영역의 크기 측정 pass에서 `request_discard`를 부릅니다. 앱은 이 값을 `NSWorkspace.accessibilityDisplayShouldReduceMotion`에서 읽습니다(`native/taide-native-app/src/motion-preference.rs` 39~48행, 실제 App 검사도 같은 경로). CI macOS 러너에서 이 설정이 켜져 있으면 그 프레임은 2 pass가 됩니다. 로컬 개발 기기는 이 설정이 꺼져 있습니다.

- 확인 방법(메인 또는 CI에서): native job에 `defaults read com.apple.universalaccess reduceMotion` 출력 step을 임시로 넣어 값을 봅니다. 이 lane은 네트워크·CI 실행을 하지 않아 확인하지 않았습니다.
- 실제 App 검사가 OS 접근성 설정을 그대로 읽는 것은 다른 검사에도 같은 환경 의존을 남깁니다. 주입 포트로 바꿀지는 이 묶음 범위 밖이라 테스트 부채로 둡니다(QA 문서 7절).

### 수정

사전 단언은 위젯이 매 pass `keep_popup_open`으로 열어 두는 실제 팝업(편집기 context menu, Shift+F10)으로 바꿨습니다. 검사는 열린 상태로 `inject_panic` 프레임(2 pass)을 지나 `num_completed_passes == 2`와 팝업이 열려 있음을 확인한 뒤, keymap 경로(`palette_commands`)로 `window.reload`를 보내고 그 프레임 직후 팝업이 닫혔음을 확인합니다. `domains/commands.rs`의 `egui::Popup::close_all(context)`를 지우면 이 사후 단언이 실패하는 것을 확인했습니다.

## 2. `실제_외부_삭제로…`: `text_contains(paint, STALE_LINE)`가 false

### 증상

CI에서 외부 삭제 전 첫 페인트에 `body`가 없었습니다. 로컬에서는 통과했습니다.

### 원인

검사 fixture는 LSP mock을 `--native-inlay-hints` 모드로 띄웁니다. 이 모드의 hint 하나는 1행 4번째 글자에 들어갑니다(`native/taide-native-app/examples/native-lsp-mock.rs` 1729~1733행). 본문 `"class\n  body\nend"`의 1행은 `  body`라서 hint가 `bo`와 `dy` 사이에 들어가고, 화면의 글자 조각에서 `body`가 이어지지 않습니다. hint 응답이 첫 페인트보다 먼저 오는지는 부하에 따라 달라집니다. 로컬에서는 보통 늦게 와서 통과했고, 부하가 큰 CI에서는 먼저 와서 실패했습니다. 같은 검사 끝의 `RESTORED_LINE`(`  restored`) 단언도 같은 위치에서 나뉘는 경쟁을 안고 있었습니다.

### 로컬 재현(결정적)

동기화 대기 뒤 inlay hint가 표시될 때까지 기다린 다음 `text_contains(paint, STALE_LINE)`를 단언하면 매번 실패합니다(QA 문서 3.2절에 출력).

### 수정

단언을 되살리고, 이 검사의 LSP mock을 hint를 비워 돌려주는 `--native-inlay-hints-empty` 모드로 바꿨습니다. 이 검사의 대상은 파일 관찰 실패와 LSP 제외이고 inlay hint가 아닙니다. hint 응답 시점이 화면 글자를 바꾸지 않으므로 첫 페인트 단언과 삭제 뒤 부정 단언이 같은 조건에서 대조됩니다.
