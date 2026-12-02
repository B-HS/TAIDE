# PROCESS — TAIDE 작업 상태

## 진행 중: 2026-12-03 세션

사용자 지시(2026-12-03 `/goal`): "나의결정은 거의 필요없을거야 필요하다해도 이전 TS 버전의 TAIDE를 보고 확장할 미래의 여지가있다면 확장하는방향으로, 아니면 기능그대로의 결정을 하는편으로 너가 자동으로 진행해 사용자 테스트(실기)는 사용자가하고 피드백을줄것이며 나머지 기능은 전체 완성". 적용: 설계·범위 결정은 원본 TS를 확인해 메인이 정하고(확장 여지가 있으면 확장 설계, 없으면 원본 그대로), 실기는 사용자 결과를 기다리며, 실기가 필요 없는 남은 작업을 끝까지 진행합니다. 배치 32·33은 진입 조건(배치 31 게이트, 사용자 실기 결과, beta 안정화)이 채워진 뒤에만 시작합니다.

세션 시작 확인(2026-12-03): `git status` 깨끗, HEAD `18a94dcf`, 집계 complete 584 / 분모 590, 미완료 6행으로 `docs/HANDOFF.md`와 같음. 미착수 항목이 가리키는 코드(`diff_view::show`, `editor_surface.rs` 적용 단계 위젯, `show_document` chrome, `editor_message::Messages` 사용처, `NativeApplication` 필드 110개)도 문서와 같음. 다른 점 1건: 보호 대상 `experiments/native-shell-spike/target/TAIDE M8 Egui Spike.app`·`TAIDE M8 Iced Spike.app`이 디스크에 없음(그 `target` 디렉터리의 생성 시각이 2026-11-30 08:02, 지운 기록 없음). `package-spike.sh` 실행 금지는 그대로 두고 문서에 현재 없음을 적음.

메인 채택(2026-12-03):

- 장애 경계의 남은 3곳은 고치는 파일이 서로 달라 lane 3개로 나눠 동시에 돌리고, 기능표의 shell-12·commands-ui-82 행과 영역 문서는 세 lane을 병합한 뒤 메인이 갱신합니다(같은 행을 세 lane이 고치면 병합 충돌).
- Diff 본문: 두 side 편집기의 입력은 경계 밖에서 먼저 끝내고, 두 side의 그리기와 diff chrome을 그 pane의 편집기 영역 경계(파일 이력 drawer는 루트 경계) 안에서 그립니다. side 편집기만 경계에 넣는 안은 diff chrome의 panic이 경계 밖에 남아 완료 조건을 못 채우므로 쓰지 않습니다.
- 텍스트 편집기 탭 내용의 fallback 범위: 본문만이 아니라 탭 내용 전체(브레드크럼·배너·찾기 위젯·Markdown 미리보기·Git footer 포함)입니다. 원본의 편집기 영역 경계가 탭 내용 전체를 감쌉니다.
- 코드 동작 말풍선은 `editor_message::Messages`로 통합합니다(HANDOFF 6절 7번의 추천안). editor-95의 남은 연결은 세 경계 lane을 병합한 뒤 별도 lane으로 합니다(peek·diff·코드 동작 코드를 세 lane이 고치는 중).
- 배치 31-A3(`include!` 테스트 복제 제거)은 경계 lane과 파일이 겹치지 않아 같은 wave에 넣습니다. 31-A1(편집기 상태 이동)은 `domains/editor.rs`·`application.rs` 전체를 고치므로 경계 lane과 editor-95를 병합한 뒤에 합니다.

- [ ] wave 1 (기준 `d80bf720`, lane 4개 동시, 2026-12-03 실행). 지시문은 `docs/utils/2026-12-03-native-lanes/<lane>.json`(경계 lane 공통 지시는 `boundary-common-note.md`)이고, `bun docs/utils/2026-12-03-native-lane-script.ts <지시문> <출력>`이 lane script(`2026-11-09-native-lane-workflow.js`)에 지시문을 넣은 실행 script를 `docs/utils/2026-12-03-native-lanes/target/<lane>.js`(git 무시)에 만듭니다. Workflow 도구의 `scriptPath`는 작업 디렉터리 안 파일만 받습니다. 재개는 같은 `scriptPath`와 `resumeFromRunId`입니다. 실행 ID: boundary-popups `wf_6520a726-98f`, boundary-chrome `wf_0a13a762-5b0`, boundary-diff `wf_495cf096-c40`, structure-a3 `wf_49de7356-755`
    - [ ] boundary-popups: 텍스트 편집기 peek·popup 그리기를 그리기 단계로(`taide-native-ui/src/editor_surface.rs` 적용 단계 위젯)
    - [ ] boundary-chrome: 텍스트 편집기 주변 chrome과 탭 내용 전체 fallback(`taide-native-app/src/domains/editor.rs` `show_document`)
    - [ ] boundary-diff: Diff·ClaudeDiff 탭과 파일 이력 diff 본문(`taide-native-ui/src/diff-view.rs`, `taide-native-app/src/domains/git.rs`)
    - [x] structure-a3: 31-A3 `include!` 테스트 복제 제거 — lane `1a5894f3`, 병합 `036139e1`, 리뷰 pass, 충돌 없음. 앱·UI가 서로의 소스를 끌어오던 8곳이 0곳, 대상 검사 87건 중 중복 19건은 UI 한 곳만 남기고 62건은 UI로 이동, 앱 전용 의존 6건은 앱에 유지. 고아 파일 18개는 메인이 lane 브랜치에서 `git rm`. 게이트 `gate-1203d`: 앱 1652(−81)·inspection 18·UI 900(+62)·editor 491·syntax 187·terminal 40·공용 crate 480 통과, 실패 0. worktree·브랜치·target(10.6GiB) 회수. QA `docs/quality-assurance/2026-12-03-native-lane-structure-a3-include-tests.md`
- [ ] wave 1 병합(lane마다 `--no-ff` 병합 → 병합 게이트 → 푸시), shell-12·commands-ui-82 판정 갱신
- [x] 31-A4 fork 위치 정리(2026-12-03, 메인 작업 트리. 디렉터리 이동은 Git 작업이라 메인이 직접 함): fork 8개를 `native/vendor/`로, LSP mock 소스를 앱 `examples/`로, 문서 자산 폴더 1개 삭제. lockfile 변경 없음(`cargo metadata --locked` 10개 통과), 앱·UI·터미널 `cargo check --all-targets`와 remote-web Wasm check 2종 통과. rhwp manifest의 없는 예제 선언 1건 삭제(새 위치에서 Cargo가 오류로 처리). 병합 게이트 `gate-1203a` 통과(앱 1733·inspection 18·UI 838·editor 491·syntax 187·terminal 40·공용 crate 480, 실패 0, 이동 전과 같은 수) 뒤 `a14819f0` 푸시. 결정 `docs/acknowledge/2026-12-03-native-vendored-fork-layout.md`, 검증 `docs/quality-assurance/2026-12-03-native-structure-a4-fork-layout.md`
- [ ] wave 2: editor-95 남은 연결(git diff 보기·peek 미리보기 편집기, 코드 동작 말풍선 통합, aria alert)
- [ ] wave 2: followups-3(기준 `036139e1`, 2026-12-03 실행 `wf_b966a936-e36`, 경계 lane 3개와 동시) — remote-web `--features inspection` 검사 1건 실패(`tabBar.tabBorder` 색 없음)의 원인 수정, native clippy 오류 등급 11건(`html-data.rs` 보이지 않는 문자 7, `snippet-session.rs` 역방향 범위 2, `editor-documentation-images-tests.rs` 읽은 양 미처리 2)
- [x] 31-A5 CI job 추가(2026-12-03, 메인): `.github/workflows/ci.yml`의 job `native`가 로컬 게이트 script를 그대로 실행. 게이트 script는 루트를 script 위치에서 구하고 `TAIDE_NATIVE_TARGET_DIR`·`TAIDE_NATIVE_GATE_ONLINE`을 받으며 실패 단계가 있으면 종료 코드 1. 검증: `bash -n`, YAML 파싱(job 3개, native 단계 7개), prettier 검사. 실제 CI 첫 실행은 `dev`로 가는 pull request 때라 미확인. workspace는 crate별 유지
- [ ] wave 3: 31-A1(편집기 상태 이동)
- [ ] wave 4(31-A1 병합 뒤): native clippy 경고 약 300건 정리와 게이트·CI에 `cargo clippy --no-deps -- -D warnings` 단계 추가(기준은 루트 workspace와 같은 기본값, `#[allow]`·임계값 완화 없음)
- [ ] 31-B1(기능표 재감사)·31-B5(보안)
- [ ] 31-B2(자동 검사 전체) — 2026-12-03 진행분: TS 검사 5종 통과(lint·prettier 대상에서 `native`·`experiments` 제외), 루트 workspace fmt·clippy·테스트 통과(clippy 5건과 옛 위치를 읽던 검사 3건 수정, `493ce084`), `taide-native-retained` 테스트 통과, remote-web `--features inspection` 1건 실패(followups-3), native clippy 첫 실행 기록. 남은 것: 최종 구조에서 게이트와 루트 workspace 테스트 재실행. 기록 `docs/quality-assurance/2026-12-03-native-gate-b2-automated-checks.md`
- [ ] 31-B6(패키징·서명·공증)·31-B7(데이터·rollback 호환) — 결정 필요 항목은 그때 원본 확인 뒤 메인 채택
- [ ] 사용자 실기 결과가 오면: 실기 3행(terminal-agent-19, preview-14·15)과 31-B3·B4 판정 갱신, 에이전트 명령 표의 남은 6건 실행
- [ ] 배치 32·33 — 진입 조건이 채워진 뒤

## 이전 상태 (2026-12-01 세션 종료 시점)

새 세션은 `docs/HANDOFF.md`를 먼저 읽습니다. 이 절은 그 요약이고 아래 "기록" 절이 근거입니다.

- 브랜치 `to_rust_native`, 작업 트리 깨끗, 실행 중인 workflow와 lane worktree 없음.
- 기능표 행 직접 집계: complete 584 / 분모 590 (99.0%). 미완료 6행: shell-12·commands-ui-82(장애 경계의 남은 그리기 지점 3곳), editor-95(안내 말풍선의 남은 연결), terminal-agent-19·preview-14·15(사용자 실기).
- 최종 병합 게이트(`8edd2039`): 앱 1733·inspection 18·UI 838·editor 491·syntax 187·terminal 40·공용 crate 480 통과, 실패 0.
- 2026-12-01에 병합한 lane 7개: status-strings, checksheet(문서만), shell-15, widgets-3, editor-defaults, followups-2, boundary-2. 게이트를 흔들던 검사 3건은 원인을 고쳤습니다.

다음 작업(시작하지 않음, 사용자가 "이후 작업은 나중에"로 정함):

- [ ] 사용자 실기: `docs/quality-assurance/2026-12-01-native-manual-checksheet.md`(A~N·Q·O·R절). 결과를 받으면 실기 3행과 31-B3·B4 판정 갱신, 에이전트 명령 표의 남은 6건 실행
- [ ] 장애 경계의 남은 그리기 지점 3곳(shell-12·commands-ui-82): Diff·ClaudeDiff와 파일 이력 diff 본문, 텍스트 편집기 peek·popup, 텍스트 편집기 주변 chrome
- [ ] editor-95의 남은 연결: git diff 보기·peek 미리보기 편집기, 기존 코드 동작 말풍선을 `editor_message::Messages`로 통합, aria alert
- [ ] 배치 31 구조 정리(31-A1·A3·A4·A5)와 자동 게이트(31-B1·B2·B5), 실기 결과를 받아 31-B3·B4 판정, 31-B6(패키징·서명·공증)·B7
- [ ] 배치 32(기본 앱 전환·beta), 배치 33(TS·Tauri·Monaco·xterm 제거) — 각 진입 조건이 채워진 뒤
- 그때 물을 것: beta 기간과 대상, GPU 장치 손실 대응 범위, 성능 게이트의 측정 횟수·통계 기준, 번들 identifier와 번들 생성 방식

2026-12-01 `/prepare-new`: `docs/HANDOFF.md`를 9절 구조(목표, 완료·진행·미착수, 결정과 기각된 대안, 작업 규칙, 미해결 질문, 환경, TODO, 문서 지도)로 다시 쓰고, 결정 기록 5건을 `docs/acknowledge/`에 추가했습니다(장애 경계 단계, TS 서비스 엔진, 휴지통 포트, shell-15 데이터 경로, 편집기 원본 기본 기능).

남은 테스트 부채는 각 lane QA 문서의 "테스트 부채" 절과 `docs/quality-assurance/2026-11-30-native-gate-fix-and-cargo-layout.md` 5·6절에 있습니다. 눈에 띄는 것: 완성 목록에 focus된 항목이 없을 때 Tab이 AI 제안 수락으로 가는 차이(followups-2 ai-completion-race QA 5절), SIGHUP을 무시하는 child의 PTY 부분 시작 정리(startup-outline-flake QA 6.6), 루트 fallback 동안 대화상자별 숨김의 App 검사(boundary-2 root-overlays-verdict QA 8절).

## 기록: 남은 전환 행 진행 (2026-11-09 ~ 2026-12-01)

사용자 지시 "모든 마이그레이션을 정확하게, 사용자 지시가 필요한 건 뒤로 미루고 최대한 자율주행". workflow 사용 선택. 기준 문서: `docs/handoff/native-completion/00-README.md`(1절 최신 사실 우선)·04 규칙·06 결정·10~16 영역 문서, lane 운영 `docs/memory/2026-10-28-native-lane-operations.md`. 모델은 TAIDE 합의대로 구현·수정 opus·xhigh, 리뷰 sonnet·xhigh. script `docs/utils/2026-11-09-native-lane-workflow.js`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/<lane>`(브랜치 `lane/<lane>`, 기준 `to_rust_native` HEAD).

시작 집계(기능표 행 직접 집계): complete 516(git-61 포함) / 분모 579 (89.1%), 미완료 63.

- [x] L1 git-diff — 1차 `37f6ddc1`(병합 `280538ce`)·2차 `d155ed4f`(병합 `36ba2a8e`), 리뷰 pass. git-40·50·editor-76·terminal-agent-68·shell-89 complete. git-42 partial(남은 것: breadcrumb 가상 diff 문서 심볼 공급). monaco refineDiff(oracle 340건)·computeMovedLines(503건) 이식. 결정 대기: 14 문서 3.3.8 원본 차이(전구 메뉴·편집기 사이 그림자·diff sticky scroll)의 행 추가 여부
- [x] L2 editor — `4c3ebc6a`(병합 `85e2a046`). editor-7·15·88·89·90 complete. editor-34 partial(실행 경로 없는 액션 13개), editor-32 partial(TS/JS, P16), settings-28 partial(editorDiffShowMoves 소비 App 검사). 리뷰 차단 1건(⌘D 세션 중 선택 발생 강조 꺼짐) 수정
- [x] L3 editor-langsvc — `e7cbfdd1`(병합 `d749952c`), 리뷰 pass. editor-57 J1·J3 일부·C1~C7·H1·H3·H4 완료(CSS 파서 oracle 93사례 일치), editor-16 CSS 부분·editor-49·32의 CSS/HTML 부분 완료. 남은 것: editor-91 색 장식·선택기와 J2, H2 HTML 링크, untitled·peek·LSP 공존 App 검사, TS/JS(P16). 수정 단계는 주간 사용 한도로 실행되지 못함(과대 판정 지적 3건은 다음 lane 지시에 포함)
- [x] L4 misc — 1차 `c32ef946`(병합 `517af518`)·2차 `83bfc1d7`(병합 `4c09fd72`). terminal-agent-55·64 complete. editor-72(br·여백·fragment·목록 역할·kbd·줄 넘는 code 조각·중첩 code·raw input·details)·preview-5(HTML 외부 수정·이름 바꾸기·새 바이트 통합 검사)·shell-5(보조 창 theme preview·WKWebView 배치)·shell-3(종료 결과 단위 검사)·terminal-agent-19(메인·보조 창 OptionAsAlt) partial. 결정 대기: shell-5 보조 창 터미널 raw input용 vendored egui-input 읽기 전용 조회, editor-72 표 AccessKit(vendored egui 또는 표 렌더 재구성)
- [x] L5 commands-ui — `e13789ac`(병합 `450ec5c2`). commands-ui 14·30~34·36~39·59·61·62·70·76·79·83·85·86·87 complete. 리뷰 차단 1건(창별 테마 교체에 ui 토큰 누락)은 병합 때 `swap_presentation_appearances`에 `tokens` 교체를 넣어 해결. 남은 것: 68·69·77·84(controls), 67·71·73·75(dialog·command·popover), 72·74(menu), 98(아이콘 23종), 1·96 잔여, 43(편집기 액션), settings-67·78
- [x] gate-fix — `b8435027`(병합). 시작 감시 복원 대기 도우미(`settle_startup_observations`)로 정지 2건, 보조 창 layout revision 증가로 실패 1건, 편집기 글꼴 fallback 꼬리를 egui 기본 Monospace로 되돌려 editor_fonts 기존 실패 수정. 구현 작업자는 API 안전 장치 오탐으로 보고 없이 끝나 메인이 diff와 검사를 직접 확인
- 2026-11-10 사용자 "여기서 멈춰"로 정지. 2026-11-30 "재개, workflow 정책 정리, subagent 금지"로 재개. 정책 `docs/acknowledge/2026-11-30-native-workflow-policy.md`(메인 Fable 5.2는 통합만, 작업자 opus·xhigh/sonnet·xhigh 명시, Agent 도구 금지, 동시 lane 4개까지)
- 2026-11-30 환경 변화: stable 툴체인이 11-22에 cargo 1.100.0으로 갱신돼 테스트 실행 파일이 `debug/build/<crate>/<hash>/out`에 생깁니다. `current_exe()/../../examples/native-lsp-mock` 가정 22곳이 fixture에서 실패해 공용 도우미 `native/taide-native-app/tests/support/lsp-mock.rs`로 교체(`61ce78a8`). 검증: 실패·정지 5건 단독 통과, `ide_selection_tests·view_state_tests·editor_fonts` 23건, `--test lsp --test lsp-recovery` 5건
- 병합본 집계(기능표 행 직접 집계): complete 548 / 분모 583 (94.0%), 미완료 35(partial 34·missing 1). 게이트 script에 단계별 제한 시간 추가(앱 7200초, 그 외 3600초)
- [x] 병합 게이트 통과 뒤 푸시(`2d705941`), 끝난 lane worktree·브랜치·target 회수
    - 게이트 1차: UI·editor(86 대상)·syntax(20)·terminal(13)·remote-web Wasm·fmt 통과, 정지 없음. 앱 실패 2건 — `code_actions_tests::실제_app의_다른_uri_참조_명령은…`은 단독 3회·모듈 9건 통과로 부하 흔들림 판정, `tests/explorer-delete.rs` 삭제 확인의 취소 버튼 첫 focus는 commands-ui lane의 공용 알림 이전으로 생긴 회귀
    - 수정 `ff58a15a`: `ui-dialog.rs` `focus_first`가 크기 측정 단계에서도 focus를 요청하고 대기 표시는 그리기 단계까지 유지(측정 단계에서 소진하면 같은 프레임 재실행 때 여는 버튼의 클릭 focus에 빼앗겨 설정 대화상자 검사 2건이 실패)
    - 재검사: UI 31 대상 734건·앱 68 대상 1582건 실패 0, remote-web Wasm·UI fmt 통과
- 2026-11-30 사용자 지시 "내가 정해야하는 내용도 원본 TAIDE를 확인하고 추천하는 방향으로 자동 진행하며 (다만 고도화 여지가있는경우 확장된설계로 구현) 각 단계를 계속 진행한다". 메인 채택: 기능표에 git-66·67·68(diff 원본 기능 3종, 14 문서 3.3.8)과 editor-92·93(구문 강조 복사·Paste As) 등록(`2d705941`, 분모 588·93.2%), 휴지통 이동의 주입 포트 분리, editor-72 표의 행 단위 Ui 재구성, shell-5 raw input용 vendored egui 읽기 전용 조회, 전역 ⌘N 제거, 실행 경로 없는 명령의 키바인딩 편집기 비활성 표시, 번들 테마 7자리 색을 `#083080`(IntelliJ Light Properties key)으로 정정. 실제 환경을 바꾸는 실행(P01~P15의 실제 실행·P23 실기·P24~P26)은 계속 보류
- 2026-11-30 W6 실행(기준 `2d705941`, lane 4개 동시): editor-color `wf_8729803b-79f`, commands-widgets `wf_b3c21af7-926`, commands-actions `wf_5fbadc7a-2b2`, misc-decisions `wf_14ba2758-038`
- [x] W6-A editor-color — `d0abb399`(병합 `a44a6b86`), 리뷰 pass. settings-28 complete. editor-91은 팔레트 연결만 남음. editor-57은 J2·H2와 내장 서비스 App 검사까지 닫히고 TS/JS만 남음
- [x] W6-B commands-widgets — `32ca9369`(병합 `27d98d7a`). commands-ui-69·72·74·75·98 complete. 리뷰 차단 1건(Welcome lucide 아이콘 누락) 수정. 남은 것: 68·77·84(소비 화면 이전), 67·73(닫힘 전환 중 입력 차단과 snippet·파일 이력 대화상자), 71, 1(App 검사 3건)
- [x] W6-C commands-actions — `368d81ff`(병합). editor-92·93 complete, 전역 ⌘N 제거·키바인딩 편집기 비활성 행·테마 색 `#083080` 정정 완료. 리뷰 차단 2건(구문 강조 복사가 실제 앱에서 단색, inPlaceReplace 다중 커서) 수정. commands-ui-43·editor-34·settings-67은 색 선택기 명령 연결 1개만 남음
- [x] W6-D misc-decisions — `ee16b099`(병합 `7a6f7bc4`), 리뷰 pass. explorer-search-16·preview-5(휴지통 포트 `taide_infra::trash::Trash`, 실제 휴지통 검사 7개를 가짜 포트로 전환)·editor-72·shell-5·git-66·67·68 complete. git-42는 TS/JS 가상 diff 문서 심볼만 남음, shell-3은 vendored eframe 셀 공유 검사(P18)만 남음
- W6 병합 뒤 집계: complete 563 / 분모 588 (95.7%), 미완료 25(모두 partial)
- 게이트(`27d98d7a`): UI 772·editor 488·syntax 187·terminal 39 통과, 앱 1633 통과·`tests/explorer.rs` 2건 실패. 원인과 수정 `ab893198`: (1) 공용 메뉴가 포인터 hover focus에도 "보이도록 스크롤"을 실행해 누름과 뗌 사이에 항목이 밀림 → 포인터 focus는 스크롤하지 않게 수정(Radix `focus({ preventScroll: true })`), 재현 검사 `포인터가_올라간_항목은_focus만_받고_메뉴를_스크롤하지_않는다` 추가, (2) 행 메뉴(약 590px)가 검사 화면 480px보다 길어 원본처럼 스크롤되므로 검사 화면 높이를 640으로, 구분선 검사 도우미가 공용 메뉴의 1px 사각형 구분선을 세도록 수정
- 게이트 script 갱신 `dff04da0`: 휴지통 `--skip` 제거(가짜 포트 전환), 앱 `--features inspection` 전용 검사(`emmet_tests`·`sticky_definition_tests`) 단계와 공용 crate(taide-infra·file·git) 단계 추가. 그동안 게이트가 inspection 전용 검사를 실행하지 않았음
- 알려진 회귀(다음 lane에서 수정): `emmet_tests::실제_emmet는_css와_scss파일의_축약식을_공급_수락하고_되돌린다` — CSS 내장 완성 추가(`e7cbfdd1`) 뒤 Emmet 후보는 생기지만 Tab 시점에 완성 위젯이 보이지 않음
- TS/JS 내장 서비스 엔진: 시스템 JavaScriptCore 채택(`docs/research/2026-11-30-native-typescript-service-jsc-spike.md`, 새 의존성 없음, 첫 요청 약 0.9초·이후 수 ms)
- 2026-11-30 W7 실행(기준 `2e0a0c71`, lane 4개 동시): followups `wf_5a4de8a8-d85`, widgets-2 `wf_9c08a71c-5b6`, ts-service `wf_5dc4599b-f9c`, boundary `wf_fa2159fe-036`. 게이트(`2e0a0c71` 직전 `dff04da0`): 앱 1638·UI 773·editor 488·syntax 187·terminal 39·공용 crate 480 통과, inspection 단계는 17 통과·Emmet CSS 1건 실패(알려진 회귀)
- [x] W7-A followups — `17fa15e2`(병합), 리뷰 pass. editor-91·34, commands-ui-43, settings-67, shell-3 complete. 독립 색 선택기는 원본처럼 처음엔 focus 없이 열고 다시 실행하면 focus. Emmet CSS 실패는 검사가 내장 CSS 완성 결과를 기다리지 않고 Tab을 누른 경쟁(제품은 원본의 같은 묶음 공급자 대기와 같음)이라 검사를 상태 기반 대기로 수정, `agent_probe`는 `81e96198` refactor로 옮겨 간 소스를 읽지 못한 낡은 단언. 메인 확인: inspection 18·관련 앱 46·eframe 1·agent_probe 10 통과
- [x] W7-B widgets-2 — `b972fde4`(병합), 리뷰 pass. commands-ui-1·67·73·84 complete. 대화상자 닫힘 전환 200ms 동안 layer를 유지해 아래 화면 입력을 막음(Radix), snippet 편집기 대화상자 4종과 파일 이력 drawer를 공용 ui_dialog로 이전. 남은 것: 68(settings 두 화면·미리보기·터미널·탐색기·git 화면의 버튼), 71(CommandInput·Empty·Group·Shortcut 공용화, 미착수), 77(ui_scroll track 인자와 남은 소비 화면 약 10곳)
- [x] W7-C ts-service — `066e4b35`(병합 `cd3effa5`), 리뷰 pass. editor-16·32·49·57, git-42 complete. 시스템 JavaScriptCore FFI(새 의존성 없음)와 전용 작업 스레드에서 원본 TypeScript 5.9.3 서비스를 실행하고 Monaco 어댑터 변환을 oracle로 대조. 자원은 gzip 2.0MB(원문 12.3MB). 측정(개발 빌드): 엔진 시작 94ms, 첫 진단 908ms, 이후 0.18ms, RSS +141MiB. 테스트 부채: 교차 문서 참조 App 검사, rename 대상 다른 문서 거절, 큰 TS 파일 연속 입력 지연, 서명 번들 JIT 속도(P23·P24). 링크 경고 `ld: __eh_frame section too large`는 병합 전후 비교 필요
- [x] W7-D boundary — `6c533885`(병합 `daa88745`), 리뷰 pass. 31-A2 A안: 편집기 그리기를 입력(경계 밖)·그리기(EditorStore 읽기만)·적용(그리기가 끝났을 때만) 세 단계로 분리, `Region::EditorArea`(pane 단위, 메인 slot·보조 창)와 `Region::App` 루트 경계. shell-12·commands-ui-82는 partial 유지 — 경계가 원본보다 좁음(텍스트 편집기의 그리기 단계와 셸 chrome 직접 render만 감쌈. 터미널·설정·미리보기·diff·claudeDiff·검색 편집기 탭 내용, peek·popup, 문제 패널, 탐색기 begin/finish의 panic은 앱 종료)
- W7 중 사용 한도로 리뷰 3건과 ts-service 마지막 구현 묶음이 실행되지 못해 2026-12-01에 같은 run을 `resumeFromRunId`로 재개(끝난 묶음은 캐시)
- W7 병합 뒤 집계: complete 577 / 분모 588 (98.1%), 미완료 11
- 메인 판단(2026-12-01): shell-12·commands-ui-82의 판정은 다른 행과 같은 기준(구현 + 실제 앱 경로 + 자동 검사, 실기는 배치 31 게이트)을 쓰되, 원본의 편집기 영역 경계가 모든 탭 내용을 감싸므로 경계 범위를 넓힌 뒤 complete로 올립니다. 경계 밖 영역을 '영역 소유 상태 + intent' 구조로 바꿔 경계 안에 넣는 후속 lane(boundary-2)을 실행합니다
- 게이트(`cd3effa5`, 실행 중인 lane 없음): 앱 1676·inspection 18·UI 793·editor 488·syntax 187·terminal 39·공용 crate 480 통과, 앱 1건 실패 `ide_selection_tests::실제_ide_선택은_초기_reveal을_제외하고…`(단독 5회 실패). 원인은 닫힘 전환 입력 차단(widgets-2): 검사가 시스템 사용량 대화상자를 닫은 직후 편집기에 focus·키를 보냄. 전환이 끝날 때까지 기다리도록 수정(`9ec9e4e1`), 모듈 3건 통과 뒤 푸시. 링크 경고 `__eh_frame section too large`는 `dff04da0` 게이트 로그에도 있어 ts-service와 무관
- 2026-12-01 W8 실행(기준 `9ec9e4e1`, lane 2개 동시): widgets-3 `wf_f4279a8b-a34`, status-strings `wf_dd330a2d-454`
- [x] W8-A widgets-3 — `48b037d5`(병합, 충돌 없음). commands-ui-68·71·77 complete. `ui_button`에 고정 id API·트리거용 frame 그리기 추가와 크기 결함 2건 수정, CommandInput·Empty·Group 머리·Shortcut 공용화, `ui_scroll` track 인자와 남은 소비 화면 이전, 미리보기 아이콘 6종을 Lucide 레지스트리로. 리뷰 차단 1건(git "저장소 만들기" 버튼 가운데 정렬 회귀) 수정. 게이트(병합본, lane 1개 부하): 앱 1700·inspection 18·UI 810·editor 488·syntax 187·terminal 39 통과, 공용 crate 단계는 알려진 `taide-infra` PTY 부하 흔들림 1건 실패 뒤 단독 재실행 480 통과. 남은 정리(다음 lane): `domains/editor.rs` 블록 안 `use`, `status-editor.rs` 아이콘의 Lucide 이전, `finish_explorer` 오류 종류 기록
- [x] W8-B status-strings — `49b8e046`(병합 `bc818130`). commands-ui-96 complete. 상태 표시줄 문자열 대입 105곳을 원본 표면(toast·인라인) 또는 실패 기록(`FailureLog`, 같은 문구 한 번만 `log::warn!`)으로 옮기고 status 필드·라벨 제거. 리뷰 차단 1건(탐색기 이동의 rename 경고가 어떤 표면에도 가지 않음) 수정. settings-78은 partial: 원본 표면 차이 2개(Go to 결과 없음 말풍선, 외부 변경 관찰 실패 인라인 오류)가 남음. 게이트(`bc818130`, lane 3개 실행 중): 앱 1684·inspection 18·UI 793·editor 488·syntax 187·terminal 39·공용 crate 480 통과, 실패 0
- 메인 채택(2026-12-01, 2026-11-30 지시에 따른 원본 기준 결정): settings-78의 남은 차이 2개를 구현하고, `11-remaining-editor-preview.md` 3.16 E표의 원본 Monaco 기본 기능 3개를 기능표에 등록(editor-94 선택 텍스트 끌어 옮기기, editor-95 커서 위치 안내 말풍선, editor-96 비정상 줄 끝 문자 확인). 분모 588 → 591
- [x] W8-E editor-defaults — `25923a99`(병합 `8e9e819e`, 충돌 없음), 리뷰 pass. editor-94 complete(선택 텍스트 끌어 옮기기), settings-78 complete(외부 변경 관찰 실패의 인라인 오류와 회복, 다른 영역 행 비고 기록), editor-96 not-applicable(원본에 확인 대화상자가 뜨지 않고, 원본이 LS·PS를 묻지 않고 지우는 것은 결함이라 재현하지 않는 메인 결정), editor-95 partial(Monaco `MessageController` 말풍선 위젯 `editor_message::Messages`를 읽기 전용 편집 시도와 Go to 결과 없음에 연결. 남은 것: git diff 보기·peek 미리보기 편집기 연결, 기존 코드 동작 말풍선을 새 위젯으로 통합, aria alert)
- [x] W9 boundary-2 — `4f0f113a`(병합 `f23ee67d`), 리뷰 pass. shell-12·commands-ui-82는 partial 유지. 끝난 범위: 공용 단계 형태(`PaintStage`: 입력 → 경계 안 그리기 → 끝났을 때만 출력 적용, panic이면 출력 폐기와 view 새 mount), pane 편집기 영역 경계 안의 Terminal·Settings·AppFile·미리보기 전 종류·SearchEditor·로딩/거절/실패/삭제된 원본 화면, 프로젝트 편집기 영역 경계(탭 바·pane tree·문제 패널이 창 전체가 아니라 그 영역만 fallback), 탐색기와 상태 표시줄의 경계 안 전환, tooltip Provider poison 회복과 아이콘 캐시·터미널 snapshot 잠금 안전화, 루트 fallback 동안 셸 밖 UI 숨김·창 단축키와 파일 drop 차단·셸 밖 UI 그리기 panic의 루트 처리. 남은 것(그리기 단계가 섞인 3곳): Diff·ClaudeDiff 탭 내용과 파일 이력 diff 본문, 텍스트 편집기 peek·popup 그리기, 텍스트 편집기 주변 chrome. editor-defaults lane이 같은 편집기 코드를 동시에 고치고 있어 작업자가 보류했습니다(QA `2026-12-01-native-lane-boundary-2-root-overlays-verdict.md` 7.1절). 실기용 fallback 유발 수단: `inspection` 빌드 + `TAIDE_NATIVE_PAINT_PANIC`(`./start.sh --fallback <영역>`). 병합 충돌 2곳(`domains/editor.rs`의 State 필드, 누락 원본 초안 화면)은 양쪽 변경을 모두 유지해 해결, 검사 파일 1곳을 rustfmt 결과대로 정리(`8edd2039`)
- 최종 게이트(boundary-2 병합본 `8edd2039`, 실행 중인 lane 없음): 앱 1733·inspection 18·UI 838·editor 491·syntax 187·terminal 40·공용 crate 480 통과, 실패 0, remote-web Wasm check와 fmt 5종 통과
- 2026-12-01 사용자 결정 8건(`docs/acknowledge/2026-12-01-native-user-decisions.md`): 실기는 사용자가 직접(에이전트는 체크시트만 준비, GUI를 띄우지 않음), P01~P15 실행 전부 허용, shell-15는 Tauri와 같은 경로·Keychain 서비스명으로 구현만, 경계 범위는 원본 전체, 배치 31 구조 정리에 한해 Cargo·remote-web 경로 변경 허용, 출시 단계(P24~P26)는 게이트 통과 뒤 위임, 휴지통 R1 종결, PROCESS 옛 절 이동
- 2026-12-01 추가 실행(기준 `bd25ca68`, W8과 동시): shell-15 `wf_44475bb7-60f`, checksheet `wf_38e5700d-485`
- [x] W8-C shell-15 — `86331e61`(병합), 리뷰 pass. shell-15 complete. `--data-dir` 없는 실행은 Tauri와 같은 데이터 폴더·Keychain 서비스명·로그 파일(`~/Library/Logs/net.gumyo.taide/TAIDE.log`, 원본 tauri-plugin-log와 같은 형식·40,000바이트 회전)을 쓰고, 원본 단일 인스턴스 소켓(`/tmp/net_gumyo_taide_si.sock`)을 같은 프로토콜로 써서 Tauri 앱과 서로 인자를 넘깁니다. `--data-dir` 실행은 격리 그대로. 리뷰 중 결함 1건 수정(파일 로그가 `egui_winit`의 키 입력 trace를 남김 → Warn으로 제외). 실제 데이터 왕복·Tauri 공존·로그 확인은 체크시트 O절. 게이트(병합본, lane 2개 부하): 앱 lib 2건 실패 — `startup_tests::actual_app의_아웃라인…`은 단독 3회 통과(부하 흔들림), `ai_completion_tests::실제_ai_inline의_후보확장은…`은 shell-15가 없는 빌드에서도 단독으로 통과·실패가 섞이는 기존 경쟁(`docs/quality-assurance/2026-11-30-native-gate-fix-and-cargo-layout.md` 6절). 나머지 단계 통과
- 2026-12-01 W9 실행(기준 `4f0f41e8`, editor-defaults와 동시): boundary-2 `wf_7d521e28-e34`, followups-2 `wf_7acc00d9-aa1`
- [x] followups-2 — `849414d6`(병합 `ea394bae`, 충돌 없음), 리뷰 pass. 원인 3건 확정·수정: (1) AI 인라인 검사는 제품 결함(완성 목록이 열린 뒤 LSP 공급자 집합이 바뀌면 세션을 닫음 → 원본 `suggestModel`처럼 목록을 유지한 채 재요청하는 `cache::retarget`), 수정 뒤 단독 30회 통과, (2) 아웃라인 검사는 검사 결함(손으로 넣은 read_only를 디스크 관찰이 되돌림 → 실제 손실 디코딩 파일로), (3) `taide-infra` PTY 검사는 제품 결함(`PtySpawnOwner::drop`이 child 회수 전에 writer를 놓아 회수가 끝나지 않음 → 해제 순서 수정). 리뷰 반영으로 재요청 때 단어 후보가 사라지는 결함과 snippet 선택지 세션이 닫히는 결함도 수정. 작은 정리 4건 완료. 메인 판단: Lucide `Music`은 원본이 쓰는 아이콘이라 유지, SIGHUP을 무시하는 child의 강제 종료 승격은 공용 crate의 새 종료 정책이라 하지 않음(남은 위험, QA `2026-12-01-native-lane-followups-2-startup-outline-flake.md` 6.6)
- 게이트(editor-defaults·followups-2 병합본 `ea394bae`, lane 1개 부하): 앱 1715·inspection 18·UI 830·editor 491·syntax 187·terminal 39·공용 crate 480 통과, 실패 0. 직전 게이트(editor-defaults만 병합한 `8e9e819e`)는 AI 인라인 검사 1건만 실패했고 followups-2 병합으로 해소
- 집계(2026-12-01 종료 시점): complete 584 / 분모 590 (99.0%), 미완료 6(shell-12·commands-ui-82는 남은 그리기 지점 3곳, editor-95는 남은 연결, 실기 3행)
- lane 회수 절차 보정: target은 `cargo clean --target-dir <절대 경로>`만으로 디렉터리째 지워지므로 따로 삭제 명령을 붙이지 않음(변수 경로 삭제는 안전 검사가 막음). shell-15 lane의 실패 실행이 시스템 임시 폴더에 남긴 `taide-native-file-log-<uuid>` 디렉터리 1개는 지우지 않고 둠
- [x] W8-D checksheet — `e923a69b`(병합 `08d3b031`). `docs/quality-assurance/2026-12-01-native-manual-checksheet.md`(421줄, 실행 14회 분량의 A~N절과 준비 P절, "뒤 단계" 4개, 에이전트 명령 표 12행). 리뷰 차단 3건(편집기 합자 기대 결과가 근거와 반대, Clear Recent가 열린 프로젝트를 지우지 않음, hook 전달 방식 설명 오류) 수정. 코드로 확정하지 못한 기대 결과는 "확인 필요"로 표시
- [x] 에이전트 실행분 1차: 알림 전송·`/usr/local/bin/taide` 조회·taplo 내려받기 해시 대조·GitHub 연결 4건 통과(`docs/quality-assurance/2026-12-01-native-agent-run-permissions.md`). 나머지 6건은 사용자의 해당 절 실기 전후에 실행
- 한도 기록: 2026-12-01 08시 무렵 주간 한도(10시 해제), 10시 19분 무렵 5시간 한도(11시 30분 해제), 13시 30분 무렵 5시간 한도(17시 해제)로 lane이 세 번 중단됐고 그때마다 `resumeFromRunId`로 재개(12시 06분, 18시 06분)
- 2026-12-01 사용자 지시 "지금 도는 workflow 3개까지만 하고 docs를 최신으로 맞춘 뒤 끝낸다, 이후 작업은 나중에": boundary-2·editor-defaults·followups-2를 끝으로 새 lane을 시작하지 않음. 저장소 루트에 `start.sh` 추가(격리 데이터로 native 앱 빌드·실행, `--release`·`--no-build`·`--log`·`--real-data`·`--fallback`)
- 배치 31~33과 실기 행은 시작하지 않았고 맨 위 "현재 상태" 절의 다음 작업 목록으로 옮겼습니다

> 2026-10-16 이전 절(배치 24 이하 4155줄)은 `docs/history/2026-12-01-process-archive-to-native-batch-24.md`로 옮겼습니다(2026-12-01).

