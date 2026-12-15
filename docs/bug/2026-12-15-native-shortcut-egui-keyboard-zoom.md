# ⌘+·⌘0(과 앱 키맵이 쉬는 동안의 ⌘=·⌘-)가 앱 전체 UI 배율을 바꾼다

- 날짜: 2026-12-15
- 분류: 단축키 판정 차이(원본에 없는 동작)
- 수정 기록: `docs/quality-assurance/2026-12-15-native-lane-fix-desktop-15-audit.md` 3.3절

## 증상

native 앱에서 ⌘+(⌘⇧=)를 누르면 편집기 글꼴이 아니라 창 안 UI 전체가 커지고, ⌘0은 그 배율을 되돌립니다. 확인 대화상자처럼 앱 키맵이 잠시 꺼진 상태에서는 ⌘=·⌘-도 편집기 글꼴 대신 UI 전체 배율을 바꿉니다. 바뀐 배율은 창 크기 저장 계산(`window-state.rs` `observe`의 `zoom_factor`)에도 들어갑니다.

## 원본

원본 앱 키맵(`src/shared/lib/keymap/keymap.ts` 137-138)의 배율 관련 키는 `font-size-up` ⌘=, `font-size-down` ⌘- 두 개이고 둘 다 편집기 글꼴 크기만 바꿉니다(`src/app/providers/keybindings-runtime-provider.tsx` 58-62). ⌘+·⌘0에는 앱·Monaco 기본 바인딩이 없고, Tauri WKWebView는 페이지 확대 단축키를 켜지 않아 아무 일도 일어나지 않습니다.

## 원인

egui `Options::zoom_with_keyboard`의 기본값이 `true`라(`native/vendor/egui-input/src/memory/mod.rs` 335) 매 pass 끝(`context.rs` `end_pass` 2684-2686)에 `gui_zoom::zoom_with_keyboard`가 남은 입력에서 ⌘+·⌘=·⌘-·⌘0을 소비하고 `zoom_factor`를 바꿉니다. 앱 키맵이 ⌘=·⌘-를 먼저 소비할 때만 가려졌고, 키맵에 없는 ⌘+·⌘0과 키맵이 꺼진 상태의 ⌘=·⌘-는 egui 기본 동작으로 흘렀습니다. native 앱은 이 옵션을 끈 적이 없습니다.

## 해결

`NativeApplication::new_with_overrides`(`native/taide-native-app/src/application.rs`)가 시작할 때 `zoom_with_keyboard`를 끕니다. 편집기 글꼴 키(⌘=·⌘-)는 앱 키맵이 그대로 처리합니다.

## 재현

앱 `shortcut_audit_tests::실제_app은_원본에_없는_화면_배율_키로_전체_ui를_확대하거나_축소하지_않는다`: 고치기 전 포커스 없음 상태의 ⌘+에서 `zoom_factor`가 1.0에서 바뀌어 실패, 고친 뒤 포커스 없음·편집기 포커스 모두 배율이 그대로이고 ⌘=는 편집기 글꼴만 키워 통과.
