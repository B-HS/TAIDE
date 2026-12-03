# 원격 브라우저 클라이언트 사양의 결정(D1~D11) 처리

> 최종 갱신일: 2026-12-04 · 메인 채택(2026-12-03 `/goal` 지시에 따른 자동 결정)과 사용자 결정 대기 항목을 나눠 적습니다.

## 배경

조사 lane(remote-web-survey, 병합 `df516fff`)이 사양 문서 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md`를 만들었습니다. 요지:

- 원본은 같은 TS 화면을 브라우저에 내려 주고 호출만 WebSocket으로 바꿉니다. 서버가 허용하는 명령 177개, 거부 29개.
- native 서버 쪽은 177개 명령의 라우팅·정책·이벤트 중계·로그인·세션·정적 자산 catalog가 코드와 합성 자산 검사 기준으로 끝나 있습니다.
- `native/taide-remote-web`(24개 파일, 7,179줄)은 전송·재연결, 단일 파일 편집, 설정·키바인딩·스니펫·테마 편집기만 연결돼 있고 177개 가운데 43개 명령만 부릅니다. 셸 화면 틀, 탐색기, 검색, Git, 터미널, 미리보기, 명령 팔레트가 비어 있습니다.
- 남은 일은 lane 9개(A 진입점·자산, B 공용 기반, C shell, D editor, E explorer-search, F git, G terminal-agent, H settings, I preview), 묶음 30개입니다. 큰 묶음이 12개입니다.
- 사양 8절이 결정 11개(D1~D11)를 올렸습니다.

## 메인 채택 (원본 구조를 따르는 설계 결정)

| 번호 | 결정 | 이유 |
| --- | --- | --- |
| D3 | 제품 진입점은 `native/taide-remote-web` 안에 feature `web-entry`로 둡니다 | 바깥 wrapper crate는 같은 코드를 한 겹 더 감쌀 뿐이고 lock이 하나 더 생깁니다. 단, 이 결정의 실행은 동결 해제(아래 사용자 결정 1번) 뒤입니다 |
| D4 | 앱 crate에 있는 순수 UI 위젯을 `taide-native-ui`(host 없이 컴파일되는 부분)로 옮겨 데스크톱과 브라우저가 같은 위젯을 씁니다 | 원본이 같은 화면을 그대로 내려 주는 구조입니다. 원격 전용으로 다시 만들면 화면이 두 벌이 되어 어긋납니다. 픽셀 스트리밍은 원본 설계가 기각한 방식입니다 |
| D6 | 구문 강조는 remote-web이 `taide-native-syntax`를 직접 의존합니다 | 원본도 브라우저 쪽에서 강조합니다. 서버가 토큰을 보내는 새 명령은 원본에 없는 허용 명령을 만듭니다 |
| D7 | 터미널은 `taide-native-terminal`을 에뮬레이터 부분과 host 부분으로 나누고 브라우저가 PTY 바이트를 직접 해석합니다 | 원본 xterm.js 구조와 같습니다. 화면 격자를 보내는 새 프로토콜은 원본에 없습니다 |
| D9 | 원격 설정 화면은 원본처럼 Performance section만 숨기고 나머지를 보입니다 | 원본 `settings-view.tsx`의 동작입니다. 동결 중에 정한 "8개만 보이기"(`06-decisions.md` 6.6절 1번 A)는 동결을 전제로 한 임시 결정이었고, 동결 해제와 함께 이 결정으로 바뀝니다 |
| D10 | 기능표에 원격 영역 표를 새로 두고 묶음마다 행을 더합니다 | 데스크톱 행의 판정과 섞이지 않습니다 |
| D11 | 배치 33 뒤의 원격 브라우저 검사는 사용자 실기 체크시트를 기본으로 합니다 | 새 검사 도구 도입은 허락 항목이고, 자동 검사가 꼭 필요해지면 그때 묻습니다 |
| CSP | 원격 페이지의 CSP `script-src`에 `'wasm-unsafe-eval'`을 더하는 것을 기본 가정으로 하고, lane A의 첫 묶음에서 loopback 실기로 확인합니다 | 원본은 Wasm을 내려 주지 않아 대응 문자열이 없습니다. 브라우저가 Wasm 컴파일을 허용하는 가장 좁은 지시어입니다 |

## 사용자 결정 (2026-12-04, 선택형 질문의 답)

| 항목 | 답 | 적용 |
| --- | --- | --- |
| 동결 해제와 Cargo 변경, wasm-bindgen CLI 설치(D2) | "해제하고 진행" | `native/taide-remote-web`의 소스·`Cargo.toml`·lockfile(remote-web lock과 `tests/browser-probe` lock) 변경을 허용합니다. Cargo 변경은 사양 7.2절 표에 적힌 것까지이고, wasm-bindgen CLI 0.2.129는 빌드 디렉터리 아래에 설치합니다(네트워크 1회). 2026-10-06의 동결 결정은 여기서 끝납니다 |
| D1 beta 순서 | "원격 없이 먼저 시작" | 배치 32-4의 beta는 원격 접속을 뺀다고 알리고 시작합니다. 원격 클라이언트는 TS 제거(배치 33) 전에 끝냅니다 |
| D5 CJK 글꼴 | "Noto Sans KR + JP" | SIL OFL 1.1. 글꼴 파일의 출처 URL·버전·SHA-256·라이선스 전문을 저장소에 기록하고 `THIRD_PARTY_LICENSES.md`를 갱신합니다(lane B의 B3) |

아직 정하지 않은 것:

- D8 PDF 미리보기: 브라우저 내장 보기가 서버의 sandbox CSP 아래에서 되는지 실기로 먼저 확인합니다(lane I의 I4 전). 안 되면 새 PDF 렌더 crate 도입과 "원격에서는 미지원" 표시 가운데 사용자에게 묻습니다.
- 사양 7.2절 표에 없는 새 외부 의존이 필요해지면 그때 묻습니다.

## 실행 순서

- lane 지시문 9개를 사양 6.1절 표에서 생성해 두었습니다: `docs/utils/2026-12-03-native-lanes/rw-{entry,base,shell,editor,explorer-search,git,terminal-agent,settings,preview}.json`, 공통 지시 `remote-web-common-note.md`, 작업자 지시문 전문 `prompts/rw-*.md`. 생성 script는 `bun docs/utils/2026-12-04-native-remote-web-lanes.ts`(사양 표가 바뀌면 다시 실행하고 `prettier --write`).
- 순서(사양 6.3절): rw-entry의 A1 → (A2 → A3 → A4)와 rw-base(B1 → B2·B3·B4)를 나란히 → B1이 끝나면 영역 lane(rw-shell, rw-editor, rw-explorer-search, rw-git, rw-terminal-agent, rw-settings, rw-preview)을 4개까지 나란히. lock을 바꾸는 묶음(A1, D3, G1, I3)은 서로 직렬입니다.
- 메인의 준비(2026-12-04에 끝냄): 기능표 끝에 "원격 브라우저 클라이언트 (remote-web)" 절과 영역별 빈 표 9개를 만들었고, 집계 script에 `--remote`(원격 행만 따로 셈)를 더했습니다. 원격 행 ID는 `remote-<영역>-<번호>`라 데스크톱 집계에 들어가지 않습니다. `06-decisions.md`의 동결 행과 6.6절 1번, `30-pending-permissions.md` 머리, `04-rules-and-conventions.md` 4절 3번에 해제 갱신을 적었습니다.
- lane 병합 때 주의: `docs/utils/2026-12-03-native-matrix-merge.ts`는 lane이 새 행을 더하면 멈춥니다. 원격 lane은 행을 더하는 것이 정상이므로 기능표 충돌은 원격 절의 해당 영역 표만 손으로 합칩니다(lane마다 자기 영역 표만 고치므로 겹치지 않습니다).
- 그 전에 clippy-native, followups-5, gate-b4를 끝냅니다(UI crate와 앱을 넓게 고치는 lane이라 먼저 병합).
