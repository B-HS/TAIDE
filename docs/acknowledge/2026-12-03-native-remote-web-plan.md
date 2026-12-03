# 원격 브라우저 클라이언트(remote-web)의 동결 해제 계획

> 최종 갱신일: 2026-12-03 · 메인 채택(2026-12-03 `/goal` 지시에 따른 자동 결정). 동결 자체는 2026-10-06 사용자 결정입니다.

## 배경

- 원본 TS 앱은 원격 접속을 켜면 같은 화면을 브라우저에 내려 줍니다. native에서는 그 화면을 `native/taide-remote-web`(egui, Wasm)이 대신해야 합니다.
- 2026-10-06 사용자 결정: "`native/taide-remote-web`은 데스크톱 native 대응 완료 전까지 동결, 컴파일만 유지"(`docs/acknowledge/2026-10-06-native-transition-decisions.md`, `docs/handoff/native-completion/06-decisions.md` 75행). 기능표에는 동결 1행(preview-39)이 있고 분모에서 빠져 있습니다.
- 2026-12-03 패키징 lane(gate-b6)이 확인한 사실: 동결 crate에 제품용 웹 진입점(cdylib, `wasm_bindgen(start)`, `index.html`)이 없고 저장소에 wasm-bindgen CLI가 없어, native 번들에 `Contents/Resources/remote-public/`을 넣지 못합니다. 그 상태에서 원격 접속을 켜면 서버가 자산 manifest를 찾지 못해 시작이 실패로 닫힙니다(개발 빌드와 같은 동작). 근거 `docs/quality-assurance/2026-12-03-native-gate-b6-local-bundle.md` 6절.
- 지금 crate 규모: 24개 파일 약 7,200줄. `docs/quality-assurance/2026-10-04-m8-native-remote-assets.md`는 "Rust 원격 UI 자체, 자산 생성·패키징, 실제 App 호출부는 미완료"라고 적었습니다.

## 결정

1. 동결은 2026-10-06 결정대로 데스크톱 쪽 배치 31(구조 정리와 자동 게이트)이 끝날 때까지 유지합니다. 그동안 remote-web 소스는 바꾸지 않습니다.
2. 배치 31의 자동 부분이 끝나면 조사 lane(remote-web-survey)을 먼저 실행해 사양 문서(`docs/research/2026-12-03-native-remote-web-unfreeze-spec.md`)를 만듭니다. 조사는 읽기 전용이라 동결을 어기지 않습니다.
3. 사양이 나오면 그 작업 분해대로 구현 lane을 실행합니다. 이 시점이 동결 해제입니다.
4. 원격 클라이언트는 배치 33(TS·Tauri 제거)의 선행 조건입니다. TS를 지우면 원격 화면이 이 crate뿐이기 때문입니다. 배치 32(기본 앱 전환)의 beta를 원격 클라이언트 없이 시작할지는 사양의 규모를 본 뒤 사용자에게 묻습니다(아래 "사용자에게 물을 것").
5. 그 전까지 native 번들은 `remote-public/` 없이 조립하고, 조립 script(`scripts/package-native.ts`)는 경고만 냅니다. 원격 자산 단계를 구현할 때 그 경고를 실패 단계로 바꿉니다.

## 이유

- 원본에 있는 기능이므로 재현 대상입니다. 건너뛰면 TS 제거 뒤 원격 접속이 없어집니다.
- 데스크톱과 같은 UI crate를 쓰므로, 데스크톱 쪽 구조가 안정된 뒤에 연결하는 편이 다시 고치는 일이 적습니다(동결 결정의 취지).

## 기각된 대안

- 지금 바로 동결을 풀어 병행: 2026-10-06 결정과 다르고, 경계·감사 수정으로 UI crate가 계속 바뀌는 중이었습니다.
- 원격 접속을 native 범위에서 제외: 원본 기능을 없애는 결정이라 메인이 정할 수 없습니다.

## 사용자에게 물을 것 (사양이 나온 뒤)

- beta(배치 32-4)를 원격 접속 없이 시작할지, 원격 클라이언트를 끝낸 뒤 시작할지. 추천은 사양의 규모가 lane 4개 이하면 끝낸 뒤 시작, 그보다 크면 "원격 접속은 beta에서 제외"를 알리고 먼저 시작하는 것입니다.

## 실행 위치

- 지시문: `docs/utils/2026-12-03-native-lanes/remote-web-survey.json`, 작업자 지시문 전문 `docs/utils/2026-12-03-native-lanes/prompts/remote-web-survey.md`.
- 2026-12-03의 규모 추정(조사 전, 오차 큼): 조사 1 + 영역별 구현 4~8 + 자산 생성·패키징 1 lane.
