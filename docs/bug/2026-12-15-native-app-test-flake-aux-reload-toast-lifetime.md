# 보조 창 window reload 검사: 두 창의 toast가 4초 수명으로 닫혀 메인 창 toaster 단언이 실패한다

- 날짜: 2026-12-15
- 대상 검사: `application::domains::commands::tests::실제_app_보조_창_window_reload는_그_창_toaster와_팔레트만_비우고_메인_창_fallback과_toast는_남긴다`
- 처음 관찰: fix-desktop-4 overload 묶음 16-thread 실행 A·C, exit 묶음 16-thread 실행 2(`application-commands-tests.rs:866:5: the main window toaster is another window's`, `left: []`)
- 분류: 검사 결함(fix-desktop-4가 닫은 팔레트 panic 검사와 같은 모양, toast 수명 4초 안에 다음 단계까지 간다고 가정). 제품 동작은 원본(sonner)과 같습니다.
- 수정 기록: `docs/quality-assurance/2026-12-15-native-lane-fix-desktop-9-remaining.md` 3절

## 원인

- 검사는 메인 창 toaster와 보조 창 toaster에 `Instant::now()`로 toast를 하나씩 넣고, 보조 창 팔레트로 `window.reload`를 실행한 뒤 "보조 창 toaster는 비고 메인 창 toaster는 남는다"를 단언합니다.
- toast는 `LIFETIME` 4,000 ms 뒤 닫히고, 수명은 `paused = hidden || expanded || interacting`일 때만 멈춥니다(`native/taide-native-ui/src/toast.rs` 20·627~660·818행). 메인 창 toaster는 logic의 `background_tick`(`application.rs` 1041~1044행), 보조 창 toaster는 그 창 pass의 `tick_auxiliary_toasts`(`domains/shell.rs` 1461~1466·1633행)에서 실제 시계로 줄어듭니다.
- toast를 넣은 뒤 단언까지 `settle`, 팔레트 열기·명령 고르기 대기 세 번, reload 대기가 있어 부하에서 4초를 넘기면 메인 창 toast가 먼저 닫혀 `left: []`가 됩니다. 보조 창 toast도 같은 시간에 닫히므로, 그 경우 "reload가 보조 창 toaster를 비운다" 단언은 reload와 무관하게 참이 됩니다.

## 재현(결정적)

임시 주입: 두 toast를 넣고 보조 창 toast를 확인한 직후 4,300 ms 대기(toast 수명보다 김). 고치기 전 검사: `panicked at src/domains/../application-commands-tests.rs:867:5: assertion left == right failed: the main window toaster is another window's left: [] right: ["synthetic failure before reload"]`(부하 실패와 같은 단언·값).

## 해결

toast를 넣은 직후 sonner 단축키 Alt+T(`toast.rs` 767~775행)를 두 창에 각각 보냅니다: 보조 창은 그 창 pass의 입력(`RoutedEvents`)으로, 메인 창은 같은 프레임의 메인 입력으로. 펼친 toaster는 수명이 멈추므로 이후 단언이 시간과 무관하게 reload의 효과(보조 창 `layer.clear()`, `domains/commands.rs` 332~336행)만 봅니다. 같은 4,300 ms 주입을 둔 채 통과했고 주입은 지웠습니다. 대기·deadline·단언은 바꾸지 않았습니다.

## 남은 위험

- toaster를 펼치는 것은 검사 전제이며, 펼침이 풀리는 경로(toast 수가 1 이하로 줄어드는 제거, 포인터 hover 해제, Escape)는 이 검사 흐름에 없습니다.
