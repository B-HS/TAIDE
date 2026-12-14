# 2026-12-14 native 원격 전체 삭제 결정

## 1. 배경

2026-12-13 검토에서 원격 브라우저 클라이언트(`native/taide-remote-web`)의 결함이 가장 많이 나왔고, 수정 lane 1차·2차를 병합한 뒤 3차 lane 3개(`rw-fix-shell`, `rw-fix-git`, `rw-fix-preview-entry`)를 2026-12-14에 시작했습니다. 그 직후 미해결 질문을 선택형으로 묻는 중에 사용자가 원격을 폐기하기로 했습니다.

## 2. 사용자 문장과 답 (2026-12-14)

| 질문 | 답 |
| --- | --- |
| "원격 브라우저에는 에이전트(Claude Code)의 diff 제안을 수락·거절하는 화면(원본 claudeDiff 탭)이 없어서, 지금은 에이전트 diff를 데스크톱에서만 처리할 수 있습니다. 원격에도 구현할까요?" | "원격브라우저등 remote 관련은 폐기" |
| "원격 상태바에는 IDE 연결 표시가 없습니다(원격이 `ide_status`를 받아만 두고 그리지 않음). 데스크톱의 `status-ide.rs`를 UI crate로 옮겨 원격 상태바도 같은 표시를 그리게 할까요?" | "원격을 지울거라 고려 x" |
| "원격을 폐기한다고 하셨는데, 방금 시작한 lane 3개(`rw-fix-shell`, `rw-fix-git`, `rw-fix-preview-entry`)는 모두 원격 브라우저 클라이언트를 고치는 작업입니다. 지금 실행 중인 이 workflow 3개를 멈출까요?" | "지금 멈춤 (Recommended)": workflow 3개를 정지하고 worktree·브랜치·target을 회수 |
| "\"remote 관련 폐기\"의 범위는 어디까지입니까? native 쪽 원격은 두 부분입니다: 브라우저 클라이언트 crate(`native/taide-remote-web`, egui·Wasm)와 native 앱 안의 원격 서버(접속 링크 발급, 설정의 원격 접속 항목, `remote-*.rs`). 원본 TS·Tauri 앱의 원격 기능은 배치 33에서 TS와 함께 지워집니다." | "native 원격 전체 삭제 (Recommended)": 브라우저 클라이언트 crate와 native 앱의 원격 서버·설정 항목·빌드 script·게이트 단계·기능표 원격 행을 모두 지움. native 앱에는 원격 접속 기능이 없어짐. Tauri가 함께 쓰는 공용 crate는 건드리지 않음. 삭제는 영향 범위를 조사한 뒤 lane으로 진행 |

## 3. 결정

native 쪽 원격 접속 기능을 모두 지웁니다. native 앱은 원본 TS·Tauri 앱에 있던 원격 접속 기능을 제공하지 않습니다. 이것은 "원본 재현" 기준의 예외이고 사용자 결정입니다.

지우는 것:

1. `native/taide-remote-web` 전체(`tests/browser-probe` 포함)
2. native 앱의 원격 서버: `native/taide-native-app/src/remote-*.rs`(2026-12-14 기준 39개 파일, 약 15,000줄. 처음에 40개로 적었던 것은 줄 수 합계 줄을 함께 센 착오)와 그 배선
3. 설정 화면의 원격 접속 항목과 거기서만 쓰는 명령
4. `scripts/build-remote-web.ts`, `scripts/package-native.ts`의 원격 자산 단계, native 원격만 대상으로 하는 probe 도구
5. 병합 게이트의 `remote-web`·`remote-web-host`·`remote-web-probe` 단계, 기계 확인 script의 remote-web 절, CI·release의 wasm32 target과 wasm-bindgen 단계
6. UI·editor·terminal·syntax·retained crate와 앱에서 원격 클라이언트만 쓰던 코드(`cfg(target_arch = "wasm32")` 분기, 원격 lane이 더했고 다른 호출처가 없는 항목)
7. 기능표의 원격 30행과 원격 접속을 다루는 데스크톱 행은 `not-applicable`로 바꾸고 이 문서를 비고에 적음

지우지 않는 것:

- `crates/`(Tauri와 함께 쓰는 공용 crate), `src/`, `src-tauri/`. 원본의 원격 기능은 배치 33에서 TS와 함께 없어집니다.
- `native/vendor`의 fork(eframe의 web 코드 포함)
- 1차·2차 수정 lane이 데스크톱 공용 코드에 넣은 수정, UI crate를 앱과 분리한 구조와 `native-host` feature
- 날짜가 붙은 과거 기록 문서
- 사용자 데이터: 저장된 설정의 원격 관련 필드와 Keychain의 원격 비밀번호 항목을 지우는 코드를 넣지 않습니다. native가 설정을 다시 저장해도 원격 필드가 남아 Tauri 앱으로 되돌아갔을 때 그대로 쓰이게 합니다(31-B7의 왕복 호환).

## 4. 적용 (메인 해석)

- 삭제는 lane `rw-removal`로 합니다(지시문 `docs/utils/2026-12-13-native-fix-lanes/rw-removal.json`). 작업자는 파일을 지울 수 없으므로 참조를 모두 걷어 낸 뒤 지울 파일 목록을 돌려주고, 메인이 검수 때 `git rm`으로 지웁니다.
- Cargo 변경: 삭제에 따르는 것만 허용으로 해석했습니다(`native/taide-remote-web`의 Cargo 파일 삭제, 다른 native crate에서 원격 서버·wasm 전용 의존과 feature 제거, 그에 따른 lockfile 축소). 의존 추가와 버전 변경은 하지 않습니다.
- 취소한 것: 3차 lane 3개(시작 몇 분 뒤 정지, 세 worktree 모두 변경 없음, 회수함)와 4차 `rw-fix-closing`. `docs/utils/2026-12-13-native-fix-lanes/plan.json`의 남은 finding 48건과 넘어온 항목 가운데 원격 전용인 것은 고치지 않습니다. 데스크톱에도 해당하는 3건은 옮겼습니다: preview-4·preview-7은 lane `fix-desktop-3`, entry-security-5의 egui 기본 글꼴 고지는 `rw-removal`.
- 하지 않는 것: 브라우저 자동 실기, 원격 실기 체크리스트(`docs/quality-assurance/2026-12-04-native-remote-web-user-checklist.md`), 2차 lane이 남긴 원격 쪽 partial(원격 view state, 원격 접기 명령, 원격 LSP 차이, 원격 터미널 세션, 원격 Outline·Git view, probe 목).
- 같은 날 앞서 받은 답 가운데 원격에만 해당하는 것은 이 결정으로 적용하지 않습니다: 터미널 동기화 출력("지금은 두기"), 브라우저 기본 키 동작("1번이긴한데 직접 구현가능하면 직접구현하고 안되면 1번"), 미병합 커밋 `0a16ae36`(원격 HWP 미리보기)의 재적용("새 lane에서 다시 적용").
- 원격 lane 잔재: 질문 "원격이 없어지면서 쓸모가 없어진 2026-12-04의 원격 lane worktree 5개(`rw-editor`, `rw-explorer-search`, `rw-git`, `rw-preview`, `rw-terminal-agent`)와 그 브랜치 5개를 지워도 될까요? `lane/rw-preview`에는 병합되지 않은 커밋 1개(`0a16ae36`, 원격 HWP 미리보기)와 커밋되지 않은 문서 변경 4개가 있어, 지우면 함께 사라집니다."에 사용자가 "ㅇㅇ"라고 답했습니다. 지우기 전에 다섯 worktree의 상태를 다시 확인했고(미커밋 변경은 `rw-preview`의 문서 4개뿐, 미병합 커밋은 `0a16ae36` 하나뿐) worktree 5개와 브랜치 5개를 지웠습니다.

## 5. 기각된 대안

- 브라우저 클라이언트만 삭제하고 앱의 원격 서버는 남김: 접속할 클라이언트가 없는 서버와 링크 발급 화면이 남습니다.
- 작업만 중단하고 코드는 유지: 검토에서 확인된 결함이 남은 채로 게이트와 CI가 계속 그 코드를 빌드·검사합니다.
