# Wry native preview 권한 경계

Upstream: Wry 0.55.1, crates.io checksum `186f9871daa55fd9c016578b810d149de58367113db7fb72b462d2323ce19514`, MIT/Apache-2.0. 설치된 crates.io source를 그대로 복사하고 기존 license·source·upstream provenance를 보존했습니다. 원본 Tauri/root registry dependency는 변경하지 않았습니다.

추가 feature `native-preview-deny-permissions`는 기본 비활성입니다. 격리 native app의 macOS preview dependency에서만 켭니다. macOS WKUIDelegate의 file upload panel completion을 nil로 끝내 선택을 거절하고, camera/microphone capture decision을 Deny로 반환합니다. upstream은 실제 NSOpenPanel을 열고 capture permission을 Grant로 반환했으며, JS disabled/CSP만으로 이 native callback 계약을 수정하지 않습니다.

기존 delegate 함수·원래 unsafe 영역을 재사용하며 새 unsafe 영역·IPC·script·private API·OS 설정 변경은 추가하지 않았습니다. feature가 꺼진 upstream 기본 동작은 유지합니다. 이는 두 delegate 경계의 코드 계약이며 실제 OS permission prompt·codec·WebKit 모든 보안/CPU/RSS·Windows/Linux gate 완료 증거는 아닙니다.

상류 재대조(2026-12-03, 배치 31-B5): cargo registry 캐시의 wry 0.55.1 `.crate`와 바이트로 비교했습니다(`docs/utils/2026-12-03-native-vendor-upstream-diff.mjs`). 81파일 중 79파일이 같고 내용이 다른 파일은 `Cargo.toml`(feature 선언)과 `src/wkwebview/class/wry_web_view_ui_delegate.rs` 2개입니다. 파일 선택 거절은 상류의 취소 경로와 같은 `(*handler).call((null_mut(),))`를 이미 있던 `unsafe` 블록 안에서 먼저 부르는 것이고, 미디어 권한은 결정 값만 바꿉니다. 추가 파일은 이 문서와 registry 압축 해제 표식 `.cargo-ok`(7바이트, 빌드에 쓰이지 않음)였고, `.cargo-ok`는 같은 날 lane 병합 뒤에 지웠습니다. 바뀐 `.rs` 파일의 `unsafe` 줄은 상류 17줄과 같은 17줄입니다. 결과는 `docs/quality-assurance/2026-12-03-native-gate-b5-security.md` 3절입니다.
