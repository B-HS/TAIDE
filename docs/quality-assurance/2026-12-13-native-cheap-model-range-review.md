# 저가 모델 구간 전체 검토 (2026-12-13)

> 작성일: 2026-12-13 · 브랜치 `to_rust_native` · 검토 대상 HEAD `3b5fdeef` · 구간 `62694902..3b5fdeef`
> 지시와 범위 해석: `docs/acknowledge/2026-12-13-native-review-session-instructions.md`
> 행별 근거 전문(인용 코드, 실패 시나리오, 수정 제안, 반증 검증 사유): `docs/quality-assurance/2026-12-13-native-cheap-model-range-review.json`
> 이 문서의 표는 `bun docs/utils/2026-12-13-native-review-summary.ts <workflow 출력> <json> <표 md>`로 만들었습니다.

## 1. 결론

- 자동 검사는 모두 통과했습니다. 그러나 원격 브라우저 클라이언트는 진입점에서 핵심 기능이 동작하지 않습니다. 기존 검사는 실제 서버와 다른 형태의 입력을 넣거나 상태 함수를 직접 불러서 이 결함들을 잡지 못했습니다.
- 192건 중 confirmed 180(critical 11, high 22, medium 66, low 81), uncertain 7, refuted 5. 같은 결함을 여러 영역이 따로 보고한 중복이 있습니다(검색 채널 3건, 환영 탭 인자 2건, `cfg(any())` 4건, 트리 응답 2건, 터미널 Ctrl 2건, 게이트 재시도 2건 등).
- 데스크톱 native 앱 쪽 확정 결함은 적습니다: 성능 계측 스크롤 표본(high 1), 부팅 구간 경계, CI 통과용으로 지운 단언, 연결되지 않은 고아 검사 파일 3개(73건), `cfg(any())` 죽은 분기, 게이트의 앱 검사 자동 재시도.

진입점에서 동작하지 않는 것(critical, 코드 읽기와 반증 검증으로 확정):

| 기능 | 원인 | 대표 id |
| --- | --- | --- |
| 원격 검색 | `BrowserShell::poll`이 모든 채널 frame을 소비하는데 검색만 별도 id 공간을 써서 결과가 버려짐. id가 PTY·LSP 채널과도 겹침 | base-protocol-1, explorer-search-2 |
| 원격 LSP 전체 | 서버는 채널 payload를 JSON 문자열로 보내는데 클라이언트가 객체로 읽어 initialize가 끝나지 않음 | base-protocol-2, editor-lsp-ai-1 |
| 원격 새 터미널 | 서버가 `pty_spawn`의 초기 채널을 버리는데 클라이언트가 spawn 뒤 `pty_attach`를 보내지 않아 출력이 없음 | base-protocol-3, terminal-agent-1 |
| 원격 탐색기 | `tree_toggle`·`tree_refresh`·`tree_collapse_all` 응답을 버려 펼치기·접기가 화면에 반영되지 않음. 만들기·이름 변경 뒤 완료 신호가 없어 파일 조작이 영구히 막힘 | explorer-search-1, explorer-search-3 |
| untitled 탭 | 미러 목록 응답이 연결되지 않아 끝까지 빈 화면 | editor-core-1 |
| AI 인라인 편집 | 지시 입력란에 포커스가 가는 순간 세션이 취소됨 | editor-lsp-ai-2 |

흔한 경로의 오류(high)에는 파일 저장 경로 없음(editor-core-2), 서버 오류 응답 대부분이 버려짐(base-protocol-6), 터미널의 Ctrl 조합·Escape·Tab·IME·넓은 문자 표시(terminal-agent-2·3·6·8), 검색이 끝나지 않음과 Replace All 뒤 버튼 영구 비활성(explorer-search-5·6), 환영 탭 열기 항상 거부(shell-1)가 있습니다.

## 2. 방법

- 자동 검사(모두 통과): 병합 게이트 `gate-1213a` 23단계(앱 1674·inspection 18·UI 1047·editor 491·syntax 187·terminal 172·공용 512·remote host 158, 재시도 없음), 루트 workspace `fmt --check`·`clippy -D warnings`·`test`(2561 통과), TS `typecheck`·`lint`·`format:check`·`test`(2975 통과)·`typecheck:e2e`.
- 검토 workflow `wf_07d6515e-81a`: 영역 15개, 동시 4개, 작업자 30개(탐색 15, 반증 검증 15), 읽기 전용, cargo·bun 실행 없음.
    - 탐색 fable·high: 클라이언트-서버 명령 계약, 원격 LSP·AI, 진입점 보안
    - 탐색 opus·xhigh: 편집기 기본, 셸, 탐색기·검색, Git, 터미널·에이전트, 미리보기, followups-5·gate-b4
    - 탐색 sonnet·xhigh: 설정, clippy 동등성, 이동 코드 충실도, 검사 품질, CI·release
    - 반증 검증: 탐색과 다른 모델(opus 탐색 → sonnet, fable·sonnet 탐색 → opus)이 finding마다 인용 코드를 다시 읽고 confirmed·refuted·uncertain을 냈습니다.
- 한계: 모든 판정은 코드 읽기 근거입니다. 브라우저 실기는 하지 않았습니다. 영역마다 "보지 못한 파일"을 표 아래에 적었습니다.

## 3. 다음 단계

- 사용자 답 "확인된 결함 모두 수정"에 따라 수정 lane으로 넘깁니다. lane 분해와 진행 상태는 `docs/PROCESS.md`의 "저가 모델 구간 전체 검토·테스트" 절입니다.
- uncertain 7건은 수정 lane에서 검사를 써서 판정합니다.
- QA 문서와 기능표의 과대 판정(overclaim)은 해당 영역 수정 lane이 코드와 함께 고칩니다.

## 판정별 집계

| 판정 | 합계 | critical | high | medium | low |
| --- | --- | --- | --- | --- | --- |
| confirmed | 180 | 11 | 22 | 66 | 81 |
| uncertain | 7 | 0 | 0 | 2 | 5 |
| refuted | 5 | 0 | 0 | 0 | 5 |
| unverified | 0 | 0 | 0 | 0 | 0 |

## 영역별 집계

| 영역 | 내용 | finding | confirmed (critical / high / medium / low) | uncertain | refuted |
| --- | --- | --- | --- | --- | --- |
| base-protocol | 원격 클라이언트 공용 기반과 클라이언트-서버 명령 계약 (lane B) | 15 | 3 / 2 / 6 / 4 | 0 | 0 |
| editor-lsp-ai | 원격 편집기의 LSP와 AI 인라인 (lane D4, D5, D5B) | 20 | 2 / 5 / 9 / 4 | 0 | 0 |
| entry-security | 원격 클라이언트 진입점, 자산 빌드, CSP, 브라우저 경로 (lane A, B3, B4) | 7 | 0 / 0 / 1 / 6 | 0 | 0 |
| editor-core | 원격 편집기 기본, untitled, 구문 강조와 UI 편집기 host 분리 (lane D1, D2, D3) | 13 | 1 / 2 / 7 / 3 | 0 | 0 |
| shell | 원격 셸: 프로젝트, 그룹, 슬롯, 환영, 닫기 확인, 상태바, 팔레트 (lane C) | 18 | 0 / 1 / 8 / 7 | 2 | 0 |
| explorer-search | 원격 탐색기, 파일 조작, 검색 패널, 심볼 (lane E) | 21 | 3 / 4 / 12 / 2 | 0 | 0 |
| git | 원격 Git: SCM 패널, 브랜치, 커밋, 기록, diff, 선택 스테이징 (lane F) | 14 | 0 / 0 / 6 / 8 | 0 | 0 |
| terminal-agent | 터미널 에뮬레이터 분리, 원격 PTY와 탭, 에이전트와 IDE 흐름 (lane G) | 17 | 1 / 5 / 6 / 5 | 0 | 0 |
| preview | 원격 미리보기: 이미지, DOM, 스프레드시트와 문서 파서 (lane I) | 8 | 0 / 0 / 2 / 5 | 1 | 0 |
| followups-gateb4 | followups-5 lane과 gate-b4 성능 계측 lane (b22c58fc..2143e41a) | 12 | 0 / 1 / 1 / 7 | 2 | 1 |
| settings | 원격 설정 (lane H) | 7 | 0 / 0 / 0 / 5 | 0 | 2 |
| clippy-native | native clippy 경고 정리로 바뀐 코드의 동작 동등성 (62694902..9a10c051) | 1 | 0 / 0 / 0 / 1 | 0 | 0 |
| moved-code | 앱에서 UI, emulator, model crate로 옮긴 코드의 충실도와 검사 보존 | 8 | 0 / 1 / 1 / 5 | 1 | 0 |
| test-quality | 구간 전체의 규칙 우회와 검사 품질 | 17 | 1 / 1 / 4 / 10 | 0 | 1 |
| ci-release | CI, release 서명·공증, 게이트 script, 검사 격리 변경 | 14 | 0 / 0 / 3 / 9 | 1 | 1 |

## 영역별 finding

### base-protocol: 원격 클라이언트 공용 기반과 클라이언트-서버 명령 계약 (lane B)

| id | 판정 | 심각도 | 분류 | 위치 | 제목 |
| --- | --- | --- | --- | --- | --- |
| base-protocol-1 | confirmed | critical | unwired | `native/taide-remote-web/src/browser-shell.rs:93` | search_run 채널 frame이 BrowserShell에서 소비돼 검색 패널에 결과가 도달하지 않음 |
| base-protocol-2 | confirmed | critical | correctness | `native/taide-remote-web/src/browser-editor.rs:1264` | LSP 채널 payload는 JSON 문자열인데 클라이언트가 객체로 다뤄 initialize 응답을 인식하지 못함 |
| base-protocol-3 | confirmed | critical | correctness | `native/taide-remote-web/src/remote-domains/terminal_agent.rs:384` | pty_spawn 채널은 서버가 즉시 버리는데 클라이언트가 spawn 뒤 pty_attach를 보내지 않아 새 터미널에 출력이 없음 |
| base-protocol-4 | confirmed | high | correctness | `native/taide-remote-web/src/explorer-ui.rs:619` | 검색 채널 id가 Channels id 공간과 겹쳐 PTY·LSP 구독에 검색 frame이 섞임 |
| base-protocol-6 | confirmed | high | rule-bypass | `native/taide-remote-web/src/browser-editor.rs:2455` | 6개 명령 외 모든 명령의 서버 오류 응답이 버려짐(Git 커밋·pull·체크아웃, 그룹·표시, 레이아웃 변경 포함) |
| base-protocol-5 | confirmed | medium | correctness | `native/taide-remote-web/src/remote-domains/shell.rs:174` | OpenWelcome이 kind를 문자열 "welcome"으로 보내 서버 TabKind 역직렬화가 항상 실패 |
| base-protocol-7 | confirmed | medium | weak-test | `native/taide-remote-web/src/remote-surfaces-tests.rs:237` | 24개 변형 표 검사가 잘못된 OpenWelcome 인자를 기대값으로 고정 |
| base-protocol-8 | confirmed | medium | weak-test | `native/taide-remote-web/tests/lsp-d4.rs:79` | LSP·터미널 검사가 실제 서버가 보내지 않는 형태의 채널 입력으로 통과 |
| base-protocol-9 | confirmed | medium | correctness | `native/taide-remote-web/src/remote-domains/commands.rs:91` | 팔레트 FileIndex revision이 0으로 고정돼 파일 목록 도착 뒤에도 빈 순위 캐시를 재사용 |
| base-protocol-10 | confirmed | medium | correctness | `native/taide-remote-web/src/browser-editor.rs:2137` | 연결 끊김 때 pending_project_files·pending_system_usage를 비우지 않아 퀵 오픈이 영구 로딩 |
| base-protocol-11 | confirmed | medium | overclaim | `docs/quality-assurance/2026-12-04-native-lane-rw-shell-c1.md:105` | C1·E3·G2 QA 문서가 코드에 없는 오류 toast와 채널 동작을 있는 것으로 기록 |
| base-protocol-12 | confirmed | low | spec-deviation | `native/taide-remote-web/src/remote-domains/git.rs:772` | RevertHead가 git_revert_commit(HEAD) 대신 git_undo_last_commit을 보냄 |
| base-protocol-13 | confirmed | low | correctness | `native/taide-remote-web/src/remote-domains/commands.rs:374` | 탭 순환이 분할된 레이아웃에서 아무 일도 하지 않음 |
| base-protocol-14 | confirmed | low | correctness | `native/taide-remote-web/src/browser-editor.rs:1222` | LSP 세션 정지와 연결 끊김 때 채널 구독·검색 채널 매핑이 정리되지 않음 |
| base-protocol-15 | confirmed | low | correctness | `native/taide-remote-web/src/web-entry.rs:73` | 매 프레임 ShellSnapshot 전체를 두 번 복제 |

보지 못한 파일: crates/taide-remote/src/store.rs, crates/taide-remote/src/login_page.rs, crates/taide-remote/src/policy.rs, crates/taide-remote/src/types.rs, crates/taide-remote/src/protocol.rs, crates/taide-remote/src/lib.rs, crates/taide-remote-wire/src/client-tests.rs, crates/taide-remote-wire/src/tests.rs, native/taide-remote-web/src/remote-domains/preview.rs, native/taide-remote-web/src/remote-preview-tests.rs, native/taide-native-app/src/remote-dispatch.rs, docs/research/2026-12-03-native-remote-web-unfreeze-spec.md 209-464행(7절 포함, grep 외 미독), docs/quality-assurance/2026-12-04-native-lane-rw-base-b3.md

### editor-lsp-ai: 원격 편집기의 LSP와 AI 인라인 (lane D4, D5, D5B)

| id | 판정 | 심각도 | 분류 | 위치 | 제목 |
| --- | --- | --- | --- | --- | --- |
| editor-lsp-ai-1 | confirmed | critical | correctness | `native/taide-remote-web/src/remote-domains/editor.rs:902` | LSP 채널 메시지는 JSON 문자열로 오는데 LspState::message는 객체로 가정해 initialize 응답을 영영 인식하지 못함 |
| editor-lsp-ai-2 | confirmed | critical | correctness | `native/taide-remote-web/src/remote-domains/editor.rs:1875` | 인라인 편집 세션이 지시 입력란에 포커스가 가는 순간 dismiss_inline 으로 취소됨 |
| editor-lsp-ai-3 | confirmed | high | correctness | `native/taide-remote-web/src/remote-domains/editor.rs:815` | json/css/html 서버 ID가 manifest에 없고 설치 여부도 확인하지 않아 흔한 파일을 열 때마다 lsp_spawn 실패 toast |
| editor-lsp-ai-4 | confirmed | high | correctness | `native/taide-remote-web/src/browser-editor.rs:1910` | 트리거 문자 완성 요청이 그 문자를 담은 didChange 보다 먼저 전송됨 |
| editor-lsp-ai-5 | confirmed | high | correctness | `native/taide-remote-web/src/browser-editor.rs:1302` | Cmd/Ctrl+클릭 정의 이동 응답이 커서 일치 검사에서 항상 버려짐 |
| editor-lsp-ai-6 | confirmed | high | correctness | `native/taide-remote-web/src/remote-domains/editor.rs:1775` | 요청 대기 중에 입력이 이어지면 새 AI 완성 요청이 영영 나가지 않고 이전 요청도 취소되지 않음 |
| editor-lsp-ai-7 | confirmed | high | correctness | `native/taide-remote-web/src/remote-domains/editor.rs:1875` | 하나뿐인 AiState 를 모든 편집기 view 가 공유해, 포커스 없는 view 가 매 프레임 완성 상태를 지움 |
| editor-lsp-ai-8 | confirmed | medium | correctness | `native/taide-remote-web/src/remote-domains/editor.rs:410` | 완성 기본 교체 범위에 더블클릭용 mouse_word_range 를 써서 textEdit 없는 후보 수락 시 구분자·공백·들여쓰기를 지움 |
| editor-lsp-ai-9 | confirmed | medium | panic | `native/taide-remote-web/src/remote-domains/editor.rs:2224` | strip_code_fence 가 백틱 4~5개 한 덩어리뿐인 AI 응답에서 역전된 범위로 슬라이스해 panic |
| editor-lsp-ai-10 | confirmed | medium | regression | `native/taide-remote-web/src/remote-domains/editor.rs:2073` | inline_event 가 ghost 유무와 무관하게 Escape 를 항상 소비해 다중 커서·선택 해제가 막힘 |
| editor-lsp-ai-11 | confirmed | medium | spec-deviation | `native/taide-remote-web/src/browser-editor.rs:1849` | 인라인 편집 단축키가 Windows/Linux 브라우저의 Ctrl+I 에서 동작하지 않음 |
| editor-lsp-ai-12 | confirmed | medium | correctness | `native/taide-remote-web/src/remote-domains/editor.rs:1293` | 문서 URI 를 percent-encoding 하지 않아 공백·한글·대괄호·괄호가 든 경로의 진단이 표시되지 않음 |
| editor-lsp-ai-13 | confirmed | medium | correctness | `native/taide-remote-web/src/browser-editor.rs:2133` | 연결이 끊기거나 전송이 실패하면 AI pending·인라인 편집 Loading 이 풀리지 않아 이후 요청이 막힘 |
| editor-lsp-ai-14 | confirmed | medium | weak-test | `native/taide-remote-web/tests/lsp-d4.rs:79` | lsp-d4 검사가 실제 wire 모양·배선·UTF-16·진단·수락을 구동하지 않음 |
| editor-lsp-ai-15 | confirmed | medium | weak-test | `native/taide-remote-web/tests/ai-d5.rs:78` | ai-d5 검사가 300ms 디바운스·revision 거절·Tab/Escape 를 검증하지 않고 쓰이지 않는 빌더를 동어반복으로 단언 |
| editor-lsp-ai-16 | confirmed | medium | overclaim | `docs/quality-assurance/2026-12-04-native-lane-rw-editor-d4.md:36` | QA 문서와 기능표가 진입점에서 동작하지 않는 LSP·인라인 편집을 '연결됨'으로 적었고 D5 문서는 스스로 모순됨 |
| editor-lsp-ai-17 | confirmed | low | unwired | `native/taide-remote-web/src/browser-editor.rs:2114` | 재연결 시 desired_sessions 재스폰 루프와 reset_runtime·detach_connections·AI 호출 빌더가 실행되지 않는 코드 |
| editor-lsp-ai-18 | confirmed | low | correctness | `native/taide-remote-web/src/remote-domains/editor.rs:984` | 진단 하나가 형식에 맞지 않으면 그 파일의 marker 전체가 사라지고 숫자 code 는 버려짐 |
| editor-lsp-ai-19 | confirmed | low | correctness | `native/taide-remote-web/src/browser-editor.rs:1275` | 채널 End 뒤 제한 없이 즉시 재스폰하고 끝난 채널 구독을 닫지 않음 |
| editor-lsp-ai-20 | confirmed | low | correctness | `native/taide-remote-web/src/remote-domains/editor.rs:1102` | 서버가 보낸 요청(method 포함)을 id 만 보고 정의·완성 응답으로 처리하고 서버 요청에는 응답하지 않음 |

보지 못한 파일: native/taide-remote-web/src/browser-editor.rs 의 위에 적지 않은 구간(260-1130, 1390-1730, 2020-2060, 2440-2540, 2830-3040행), native/taide-native-app/src/editor-ai-edit.rs, lsp-editor-completion.rs, lsp.rs, lsp-recovery.rs, lsp-idle.rs 등 데스크톱 LSP 모듈 대부분, src/shared/lib/lsp/client.ts, src/entities/lsp/lsp-session-registry.ts 본문(JSON.parse 위치만 확인), 사양 7절(조건과 위험) 본문, src-tauri 쪽 원격 LSP 채널 구현, cargo·브라우저 실행 검증(규칙상 실행하지 않음. 모든 판정은 코드 읽기 근거)

### entry-security: 원격 클라이언트 진입점, 자산 빌드, CSP, 브라우저 경로 (lane A, B3, B4)

| id | 판정 | 심각도 | 분류 | 위치 | 제목 |
| --- | --- | --- | --- | --- | --- |
| entry-security-3 | confirmed | medium | spec-deviation | `native/taide-remote-web/src/web-entry.rs:39` | panic·테마/로케일 조회 실패·shell_colors 오류를 알리는 표면이 진입점에 없어 splash가 영구히 남거나 화면이 말없이 멈춤 |
| entry-security-1 | confirmed | low | correctness | `scripts/build-remote-web.ts:93` | --out 삭제 가드가 문자열 접두사 비교뿐이라 대소문자·symlink·target-dir 하위·저장소 밖 경로에서 rm -rf를 막지 못함 |
| entry-security-2 | confirmed | low | panic | `native/taide-remote-web/src/web-fonts.rs:58` | 글꼴 응답 바이트를 검증 없이 egui에 넣어, 글꼴이 아닌 200 응답이면 다음 frame에서 panic으로 앱 전체가 멈춤 |
| entry-security-4 | confirmed | low | unwired | `native/taide-remote-web/src/web-entry.rs:96` | 닫기 drain(request_close → flush_mirrors → Ready)을 제품 진입점에서 시작하는 경로가 없음 |
| entry-security-5 | confirmed | low | overclaim | `THIRD_PARTY_LICENSES.md:513` | 글꼴 라이선스 표기가 배포 번들과 맞지 않고 egui 기본 글꼴 고지가 없음 |
| entry-security-6 | confirmed | low | correctness | `scripts/build-remote-web.ts:313` | 일부 파일 시스템 실패가 단계별 exit code 밖(1)으로 끝나고, web/의 숨김 파일이 빌드를 17로 깨뜨림 |
| entry-security-7 | confirmed | low | overclaim | `docs/quality-assurance/2026-12-04-native-lane-rw-entry-a4.md:33` | 번들 크기·파일 수 기록이 글꼴과 후속 의존 추가 전 값에 머물러 있고 이후 재측정 기록이 없음 |

보지 못한 파일: native/taide-remote-web/web/fonts/*.ttf (바이너리, name 테이블 라이선스 메타데이터 미확인), native/taide-remote-web/font-licenses/*.txt (직접 열지 않음, B3 QA 9절 전문으로만 확인), native/taide-native-app/src/remote-assets-prepare-tests.rs, native/taide-remote-web/tests/browser-probe (close 버튼 grep만), native/taide-remote-web/Cargo.lock, tests/browser-probe/Cargo.lock (lock diff 미확인), crates/taide-remote (login_page, service, store: 로그인 페이지 CSP와 토큰 수명 구현 미확인), cargo·bun 실행이 금지라 빌드·검사·번들 생성은 실행하지 않음. 브라우저 실기 항목 전부 미확인

### editor-core: 원격 편집기 기본, untitled, 구문 강조와 UI 편집기 host 분리 (lane D1, D2, D3)

| id | 판정 | 심각도 | 분류 | 위치 | 제목 |
| --- | --- | --- | --- | --- | --- |
| editor-core-1 | confirmed | critical | unwired | `native/taide-remote-web/src/browser-editor.rs:2290` | untitled 미러 목록 응답이 poll에 연결되지 않아 untitled 탭이 끝까지 빈 화면 |
| editor-core-2 | confirmed | high | unwired | `native/taide-remote-web/src/browser-editor.rs:2666` | 파일 탭 Cmd+S의 save_requested를 show_tab이 버려 원격에서 파일 저장 경로가 없음 |
| editor-core-3 | confirmed | high | correctness | `native/taide-remote-web/src/browser-editor.rs:1517` | untitled 탭의 dirty가 DirtyState.retain에서 매번 지워져 layout_set_dirty가 나가지 않음 |
| editor-core-4 | confirmed | medium | correctness | `native/taide-remote-web/src/browser-editor.rs:2659` | 탭을 다른 pane으로 옮기거나 분할하면 커서·스크롤이 초기화되고 저장된 view state를 덮어씀 |
| editor-core-5 | confirmed | medium | spec-deviation | `native/taide-remote-web/src/files.rs:166` | view state가 firstPosition 앵커와 contributionsState를 다루지 않아 데스크톱·Monaco 상태와 서로 깨짐 |
| editor-core-6 | confirmed | medium | spec-deviation | `native/taide-native-ui/src/presentation.rs:346` | 원격 presentation이 folding을 켜지 않아 접기가 원격에서 동작하지 않음 |
| editor-core-7 | confirmed | medium | correctness | `native/taide-remote-web/src/browser-editor.rs:1786` | 편집한 프레임에서 구문 토큰이 버려지고, 키 입력마다 문법 컴파일과 문서 전체 토큰화를 다시 함 |
| editor-core-8 | confirmed | medium | unwired | `native/taide-remote-web/src/browser-editor.rs:932` | unbind_file이 제품 경로에서 호출되지 않아 닫은 파일 탭의 문서·view·토큰 캐시가 계속 남음 |
| editor-core-9 | confirmed | medium | overclaim | `docs/quality-assurance/2026-12-04-native-lane-rw-editor-d2.md:26` | QA D1~D3과 기능표가 연결되지 않은 경로를 연결됐다고 기록 |
| editor-core-10 | confirmed | medium | weak-test | `native/taide-remote-web/tests/untitled-d2.rs:51` | untitled-d2 검사가 상태 기계 함수를 직접 호출해 BrowserEditor 배선 결함을 잡지 못함 |
| editor-core-11 | confirmed | low | spec-deviation | `native/taide-remote-web/src/browser-editor.rs:1015` | untitled를 깨끗한 상태로 되돌리면 미러를 갱신하지 않아 지운 초안이 다시 복원됨 |
| editor-core-12 | confirmed | low | correctness | `native/taide-remote-web/src/mirror-writes.rs:581` | retry가 untitled 미러 실패를 지우지 않아 재연결·재시도 뒤에도 Failed가 남음 |
| editor-core-13 | confirmed | low | rule-bypass | `native/taide-native-ui/src/editor_surface.rs:449` | 비-host 대체 분기 41곳을 cfg(any())로 남겨 컴파일되지 않는 죽은 코드가 됨 |

보지 못한 파일: ferriki-textmate 0.12.0 소스: 로컬 cargo registry에 없어 wasm에서 줄당 시간 한도(Instant 사용 여부)를 확인하지 못함, tests/browser-probe/* 와 실제 브라우저 실행 동작, remote-domains/editor.rs의 LSP·AI 부분과 browser-editor.rs의 LSP/AI 배선(D4·D5), cargo test·wasm check 실행(지시에 따라 실행하지 않음)

### shell: 원격 셸: 프로젝트, 그룹, 슬롯, 환영, 닫기 확인, 상태바, 팔레트 (lane C)

| id | 판정 | 심각도 | 분류 | 위치 | 제목 |
| --- | --- | --- | --- | --- | --- |
| shell-1 | confirmed | high | correctness | `native/taide-remote-web/src/remote-domains/shell.rs:174` | 환영 탭 열기가 kind를 문자열 "welcome"으로 보내 서버에서 항상 거부됨 |
| shell-2 | confirmed | medium | correctness | `native/taide-remote-web/src/remote-domains/shell.rs:537` | 경로로 열기 대화상자가 제출 뒤 finish를 받지 못해 성공해도 닫히지 않고 확인 버튼이 영구 비활성 |
| shell-3 | confirmed | medium | spec-deviation | `native/taide-remote-web/src/remote-domains/shell.rs:622` | 닫기 확인의 Don't Save가 dirty 해제와 hot-exit mirror 정리를 하지 않아 버린 편집이 되살아남 |
| shell-4 | confirmed | medium | regression | `native/taide-remote-web/src/remote-domains/shell.rs:291` | 닫기 확인이 서버 snapshot의 tab.dirty만 보고 로컬 문서 dirty를 확인하지 않음 |
| shell-5 | confirmed | medium | overclaim | `native/taide-remote-web/src/browser-editor.rs:45` | 그룹·표시·슬롯·닫기·순서 명령의 서버 거부가 아무 표시 없이 버려짐(C1 문서는 toast가 남는다고 기록) |
| shell-6 | confirmed | medium | correctness | `native/taide-remote-web/src/remote-domains/commands.rs:300` | 키맵 route가 ResolveChord를 처리하지 않아 chord 단축키(zen, 키바인딩 편집기)가 원격에서 동작하지 않음 |
| shell-7 | confirmed | medium | correctness | `native/taide-remote-web/src/remote-domains/commands.rs:91` | 팔레트 Files 모드가 파일 목록 도착 후에도 빈 결과를 유지함(revision 0 고정으로 ranking 캐시 미무효화) |
| shell-8 | confirmed | medium | correctness | `native/taide-remote-web/src/browser-editor.rs:2903` | search_list_files 실패 시 재요청 루프와 오류 toast 반복 |
| shell-9 | confirmed | medium | correctness | `native/taide-remote-web/src/remote-domains/commands.rs:374` | CycleTab이 분할 레이아웃에서 항상 무동작 |
| shell-10 | confirmed | low | correctness | `native/taide-remote-web/src/shell.rs:316` | 새 프로젝트의 layout이 올 때까지 snapshot을 None으로 만들어 원격 화면 전체가 비고, layout_get 실패 시 복구되지 않음 |
| shell-11 | confirmed | low | correctness | `native/taide-remote-web/src/remote-domains/shell.rs:208` | 시스템 사용량 3초 폴링이 repaint 예약 없이 프레임에 기대어 유휴 시 멈춤 |
| shell-12 | confirmed | low | spec-deviation | `native/taide-remote-web/src/remote-domains/shell.rs:213` | 상세 대화상자가 열린 동안 상태바 요약 폴링이 멈춤 |
| shell-14 | confirmed | low | spec-deviation | `native/taide-remote-web/src/remote-domains/shell.rs:291` | 고정 탭 닫기 요청이 안내 없이 무시됨 |
| shell-16 | confirmed | low | spec-deviation | `native/taide-remote-web/src/remote-domains/shell.rs:271` | 환영 화면 단축키와 팔레트 단축키 표시가 사용자 keymap override를 무시 |
| shell-17 | confirmed | low | unwired | `native/taide-remote-web/src/remote-domains/shell.rs:314` | 19개 명령 중 일부 State 메서드는 검사에서만 호출되고 응답도 소비되지 않음 |
| shell-18 | confirmed | low | weak-test | `native/taide-remote-web/src/remote-domains/shell.rs:1025` | 명령 표·제출 검사가 서버 인자 타입과 대조하지 않고, '원본 순서' 검사에 두 축 동시 변경 사례가 없음 |
| shell-13 | uncertain | low | correctness | `native/taide-remote-web/src/remote-domains/commands.rs:290` | 키맵이 처리한 키 이벤트를 입력에서 제거하지 않아 포커스된 위젯이 같은 키를 다시 처리할 수 있음 |
| shell-15 | uncertain | low | correctness | `native/taide-remote-web/src/remote-domains/shell.rs:305` | 진행 중인 닫기 확인 batch를 새 요청이 덮어씀 |

보지 못한 파일: native/taide-native-ui/src/open-path-dialog-tests.rs, native/taide-native-app/src/system-usage-view-tests.rs, native/taide-native-ui/src/command-palette-tests.rs, native/taide-native-ui/src/project_group_dialog (GroupEdit 내부)·project_display_dialog, native/taide-remote-web/src/browser-application.rs (close drain 경로), UI shell.rs diff 중 can_manage_agent_hooks·branch 타입 변경의 데스크톱 측 영향(G3 영역), 실행 검사 전부(cargo/bun 미실행, 규칙상 금지)

### explorer-search: 원격 탐색기, 파일 조작, 검색 패널, 심볼 (lane E)

| id | 판정 | 심각도 | 분류 | 위치 | 제목 |
| --- | --- | --- | --- | --- | --- |
| explorer-search-1 | confirmed | critical | correctness | `native/taide-remote-web/src/explorer-ui.rs:388` | 원격 탐색기에서 tree_toggle·tree_refresh·tree_collapse_all 응답 page를 버려 폴더 펼치기·접기·새로고침·모두 접기가 화면에 반영되지 않음 |
| explorer-search-2 | confirmed | critical | correctness | `native/taide-remote-web/src/explorer-ui.rs:614` | search_run 채널을 B2 채널 레지스트리에 등록하지 않고 자체 id를 써서 검색 결과가 원격에 오지 않고, 다른 채널과 id가 겹침 |
| explorer-search-3 | confirmed | critical | unwired | `native/taide-native-ui/src/explorer.rs:879` | 원격이 create_finished·rename_finished·toggle_finished를 부르지 않아 첫 만들기·이름 변경 뒤 탐색기 파일 조작이 영구히 막힘 |
| explorer-search-4 | confirmed | high | unwired | `native/taide-remote-web/src/remote-surfaces.rs:655` | 원격 Explorer에 root·title을 설정하지 않아 프로젝트 루트에서 만들기·빈 영역 붙여넣기가 조용히 실패함 |
| explorer-search-5 | confirmed | high | unwired | `native/taide-remote-web/src/remote-surfaces.rs:773` | search_run 응답을 추적하지 않아 Panel.finish가 불리지 않고 검색이 영원히 Running에 머묾 |
| explorer-search-6 | confirmed | high | correctness | `native/taide-remote-web/src/explorer-ui.rs:202` | search_replace 응답을 버려 replace_finished가 불리지 않음: 첫 Replace All 뒤 버튼이 영구 비활성, 완료 알림·재실행·실패 보고 없음 |
| explorer-search-7 | confirmed | high | spec-deviation | `native/taide-remote-web/src/remote-surfaces.rs:615` | 검색 결과 열기가 line·column을 버리고 preview=false로 열어 매치 위치로 이동하지 않음(문서에 차이 기록 없음) |
| explorer-search-8 | confirmed | medium | correctness | `native/taide-remote-web/src/explorer-ui.rs:577` | set_view·open_search가 아이콘 없는 SlotState를 먼저 만들면 해당 사이드바가 영구히 빈 화면 |
| explorer-search-9 | confirmed | medium | rule-bypass | `native/taide-remote-web/src/explorer-ui.rs:433` | 파일 조작·트리 명령 실패를 삼킴: 서버 거부를 무시하고 invoke 오류는 아무도 읽지 않는 errors에만 쌓음 |
| explorer-search-10 | confirmed | medium | correctness | `native/taide-remote-web/src/explorer-ui.rs:175` | 붙여넣기 충돌 이름을 보이는 행만으로 한 번 계산하고 destinationExists에서 재시도하지 않아 접힌 폴더로 붙여넣기가 조용히 실패 |
| explorer-search-11 | confirmed | medium | correctness | `native/taide-remote-web/src/explorer-ui.rs:354` | tree_rows 실패 시 매 프레임 재요청하고, root_missing 프로젝트에 show_missing 화면이 없음 |
| explorer-search-12 | confirmed | medium | correctness | `native/taide-remote-web/src/explorer-ui.rs:544` | 재연결 뒤 탐색기 page·검색 상태를 다시 받지 않음 |
| explorer-search-13 | confirmed | medium | spec-deviation | `native/taide-remote-web/src/explorer-ui.rs:518` | fs:changed마다 page를 None으로 지워 탐색기가 깜빡이고 draft 입력 포커스를 잃으며, from_app 변경도 전체 재조회 |
| explorer-search-14 | confirmed | medium | spec-deviation | `native/taide-remote-web/src/explorer-ui.rs:446` | Reveal 응답이 page만 바꾸고 대상 경로를 선택·스크롤하지 않음 |
| explorer-search-15 | confirmed | medium | unwired | `native/taide-remote-web/src/remote-surfaces.rs:655` | 원격이 explorer_toolbar::show_tooltips를 부르지 않아 이름 검증 오류(중복·금지 문자)가 표시되지 않음 |
| explorer-search-16 | confirmed | medium | spec-deviation | `native/taide-remote-web/src/explorer-ui.rs:595` | OpenSearch의 replace 플래그·선택 영역 seed, Find in Folder, scope 해제가 원격에서 동작하지 않음 |
| explorer-search-17 | confirmed | medium | spec-deviation | `native/taide-remote-web/src/remote-surfaces.rs:732` | 컨텍스트 메뉴의 Copy Path·Copy Relative Path·Open to the Side·Open With·Reveal·Compare·File History가 메뉴에 보이지만 원격에서 무동작 |
| explorer-search-18 | confirmed | medium | weak-test | `native/taide-remote-web/tests/explorer-ui.rs:173` | E1·E2 host 검사가 손으로 만든 Request의 인자만 확인해 위 결함들을 하나도 잡지 못함 |
| explorer-search-19 | confirmed | medium | overclaim | `docs/quality-assurance/2026-12-04-native-lane-rw-explorer-search-e3.md:17` | QA·기능표가 symbol 모듈 shim화, search_cancel·채널 연결, Outline·Git 화면, 트리 5명령 연결을 실제보다 높게 적음 |
| explorer-search-20 | confirmed | low | unwired | `native/taide-remote-web/src/explorer-ui.rs:116` | Request::SearchCancel을 만드는 곳이 없어 view 전환·slot 폐기 때 서버 검색을 멈추지 않음 |
| explorer-search-21 | confirmed | low | spec-deviation | `native/taide-remote-web/src/remote-surfaces.rs:594` | 원격 검색이 search-on-type 설정·최근 검색 기록을 무시하고 검색 에디터 제목을 'Search'로 고정 |

보지 못한 파일: native/taide-native-ui/src/search-results.rs 196-447행 렌더 본문(BASE 대비 경로만 바뀐 이동이라 diff로만 확인), native/taide-native-ui/src/file-group-header.rs 본문 로직(이동 diff만 확인), native/taide-native-ui/src/symbol-outline.rs 본문 로직(app 사본과 동일, BASE 이전 코드), native/taide-native-ui/src/navigation-icons.rs, UI crate의 search-panel-tests.rs·search-results-tests.rs·symbol-*-tests.rs·explorer-tests.rs 내용, native/taide-native-app/src/domains/explorer_search.rs 나머지 구간(구간 내 변경은 3줄), app에 남은 고아 search-panel-tests.rs·search-results-tests.rs·file-group-header-tests.rs(E3 문서가 확인 필요로 이미 기록), 실행 검사 일체(지시에 따라 cargo·bun 미실행)

### git: 원격 Git: SCM 패널, 브랜치, 커밋, 기록, diff, 선택 스테이징 (lane F)

| id | 판정 | 심각도 | 분류 | 위치 | 제목 |
| --- | --- | --- | --- | --- | --- |
| git-1 | confirmed | medium | spec-deviation | `native/taide-remote-web/src/remote-domains/git.rs:770` | RevertHead가 revert 커밋 대신 git_undo_last_commit(reset --soft HEAD~1)을 보내고, 테스트가 이를 '원본 인자'로 고정함 |
| git-2 | confirmed | medium | correctness | `native/taide-remote-web/src/remote-domains/git.rs:307` | 모든 Git 서버 오류 응답을 조용히 버림: mutation 실패 toast 없음, status 오류(비저장소)를 기록하지 않음 |
| git-3 | confirmed | medium | spec-deviation | `native/taide-remote-web/src/remote-domains/git.rs:397` | AI 커밋 메시지: sanitize·빈 응답 처리·오래된 응답 차단·취소 토글·실패/성공 toast가 모두 없음 |
| git-4 | confirmed | medium | correctness | `native/taide-remote-web/src/remote-domains/git.rs:719` | 커밋 diff 조립 오류: 부모 없는 커밋은 같은 rev끼리 비교하고, 추가·삭제 파일은 한쪽 NotFound로 영원히 완성되지 않음 |
| git-6 | confirmed | medium | spec-deviation | `native/taide-remote-web/src/remote-domains/git.rs:254` | Git 이벤트 무효화 범위가 원본보다 좁음: status-changed는 status만, refs-changed는 branches만, fs:changed는 무시 |
| git-7 | confirmed | medium | unwired | `native/taide-remote-web/src/web-entry.rs:81` | 원격 branch 캐시가 화면 어디에도 그려지지 않고, 초기 git_status 요청도 없음 |
| git-5 | confirmed | low | correctness | `native/taide-remote-web/src/remote-domains/git.rs:427` | Shown/DiffShown이 디스패치될 때마다 네트워크 요청을 보냄: 공유 intent 계약상 매 프레임 발생 |
| git-8 | confirmed | low | weak-test | `native/taide-remote-web/src/remote-surfaces-tests.rs:932` | 선택 스테이징 테스트가 대역 반환값만 확인: 실제 줄 번호·개행 계산(BrowserEditor::git_stage_selection)은 검사 0개 |
| git-9 | confirmed | low | spec-deviation | `native/taide-remote-web/src/remote-domains/git.rs:691` | StageSelection이 충돌 파일 보호를 빠뜨림 |
| git-10 | confirmed | low | spec-deviation | `native/taide-remote-web/src/remote-domains/git.rs:594` | SelectCommit이 선택 토글을 하지 않음 |
| git-11 | confirmed | low | spec-deviation | `native/taide-remote-web/src/remote-domains/git.rs:914` | 섹션 접힘·그래프 높이 설정을 읽지도 저장하지도 않음 |
| git-12 | confirmed | low | correctness | `native/taide-remote-web/src/remote-domains/git.rs:894` | 진행 중 상태와 중복 방지가 없음: commit·init·sync·tag 생성·AI를 연속으로 보내고, 태그 대화상자는 응답 전에 닫힘 |
| git-13 | confirmed | low | correctness | `native/taide-remote-web/src/remote-domains/git.rs:315` | 늦게 온 status 응답이 새 상태를 덮고, detached HEAD에서 branch가 지워지지 않으며, 연결이 끊겨도 pending이 남음 |
| git-14 | confirmed | low | overclaim | `docs/quality-assurance/2026-12-04-native-lane-rw-git-f2.md:78` | QA 문서가 코드에 없는 상태 보관과 오류 처리를 적음 |

보지 못한 파일: native/taide-native-app/src/domains/git.rs 1-439, 491-1579, 2441-3279행 상세, native/taide-native-app/src/application-git-graph-tests.rs 1-299, 601-897행 상세, 실행 검사 전부(cargo/bun 실행 금지 규칙), 원격 remote-domains/commands.rs 키맵 경로 상세(Git Run 미연결 여부는 grep으로만 확인)

### terminal-agent: 터미널 에뮬레이터 분리, 원격 PTY와 탭, 에이전트와 IDE 흐름 (lane G)

| id | 판정 | 심각도 | 분류 | 위치 | 제목 |
| --- | --- | --- | --- | --- | --- |
| terminal-agent-1 | confirmed | critical | unwired | `native/taide-remote-web/src/remote-domains/terminal_agent.rs:295` | 원격에서 새로 spawn한 터미널은 출력을 한 바이트도 받지 못함: 서버가 pty_spawn의 onData 채널을 바로 버리는데 클라이언트는 그 뒤 pty_attach를 보내지 않음 |
| terminal-agent-2 | confirmed | high | correctness | `native/taide-native-ui/src/terminal_surface.rs:379` | 브라우저에서는 Ctrl 조합이 전부 버려져 Ctrl+C/D/Z/L/R이 PTY에 닿지 않음 |
| terminal-agent-3 | confirmed | high | correctness | `native/taide-remote-web/src/remote-domains/terminal_agent.rs:196` | 터미널 위젯에 egui 포커스 잠금이 없어 Escape는 PTY로 가지 않고, Tab과 방향키를 누르면 포커스가 터미널에서 빠짐 |
| terminal-agent-4 | confirmed | high | correctness | `native/taide-remote-web/src/remote-domains/terminal_agent.rs:690` | 64KiB를 넘는 채널 조각을 나누지 않고 core.advance에 넣어 attach replay와 대량 출력이 통째로 버려짐 |
| terminal-agent-6 | confirmed | high | spec-deviation | `native/taide-native-ui/src/terminal_surface.rs:369` | 원격 터미널에서 한글 같은 IME 조합 입력을 쓸 수 없음: IME 출력을 요청하지 않고 Event::Ime도 무시함 |
| terminal-agent-8 | confirmed | high | correctness | `native/taide-native-ui/src/terminal_surface.rs:279` | show_grid가 넓은 문자(한글·CJK·이모지)의 오른쪽 절반을 다음 spacer 칸의 배경으로 덮음 |
| terminal-agent-5 | confirmed | medium | spec-deviation | `native/taide-remote-web/src/remote-domains/terminal_agent.rs:182` | attach와 spawn 대기 중의 크기 변화를 PTY에 알리지 않음(원본은 handleReady에서 resize, spawn 뒤 크기 재확인) |
| terminal-agent-7 | confirmed | medium | correctness | `native/taide-remote-web/src/remote-domains/terminal_agent.rs:736` | 재연결 때 코어를 비우지 않은 채 재attach해서 scrollback replay가 기존 화면 뒤에 한 번 더 쌓임 |
| terminal-agent-9 | confirmed | medium | unwired | `native/taide-remote-web/src/remote-domains/terminal_agent.rs:204` | spawn·attach 실패, 코어 오류, 프로세스 종료를 화면에 보이지 않아 사용자는 빈 터미널만 봄(원본은 실패·종료 화면과 재시작 버튼) |
| terminal-agent-10 | confirmed | medium | correctness | `native/taide-remote-web/src/remote-domains/terminal_agent.rs:725` | spawn 응답 전에 연결이 끊기면 pending을 지워 탭이 영구히 빈 세션으로 남고, 서버의 셸은 고아가 됨 |
| terminal-agent-11 | confirmed | medium | weak-test | `native/taide-remote-web/src/remote-domains/terminal_agent.rs:1059` | resize 검사가 State의 resize 경로를 거치지 않고, 검사가 직접 보낸 pty_resize 인자를 그대로 단언함 |
| terminal-agent-12 | confirmed | medium | spec-deviation | `native/taide-remote-web/src/remote-domains/terminal_agent.rs:489` | IDE save/diff/close-tab 처리가 원본과 다름: save는 사용자 클릭을 기다리고, ideAutoOpenDiff를 무시하며, close-tab 요청이 와도 대기 diff를 지우지 않음 |
| terminal-agent-13 | confirmed | low | overclaim | `docs/quality-assurance/2026-10-09-native-function-matrix.md:823` | G2 기능표·QA가 Ctrl+문자·Escape·Tab 입력과 spawn을 동작한다고 적었지만 실제 코드에서는 동작하지 않음 |
| terminal-agent-14 | confirmed | low | unwired | `native/taide-remote-web/src/remote-domains/terminal_agent.rs:76` | hooks·ide_status·ide_events·terminal_events는 저장만 하고 아무도 읽지 않음(agent_list마다 보내는 agent_hooks_status 호출도 결과가 버려짐) |
| terminal-agent-15 | confirmed | low | correctness | `native/taide-remote-web/src/remote-domains/terminal_agent.rs:234` | 탭에 저장된 sessionId가 바뀌어도(데스크톱에서 재시작 등) 기존 Session을 그대로 써서 원격 탭이 옛 세션에 머묾 |
| terminal-agent-16 | confirmed | low | spec-deviation | `native/taide-remote-web/src/remote-domains/terminal_agent.rs:712` | spawn 응답 전에 친 입력을 조용히 버림(원본은 pendingInput에 모았다가 spawn 뒤 보냄) |
| terminal-agent-17 | confirmed | low | correctness | `native/taide-remote-web/src/remote-domains/terminal_agent.rs:679` | 동기화 출력(DEC 2026) 타임아웃 flush를 하지 않아, 끝 표시가 오지 않으면 화면이 갱신되지 않음 |

보지 못한 파일: native/taide-native-terminal/emulator/src/input.rs, selection_bounds.rs, selection_text.rs 본문(diff 통계상 이동만, 내용 변경 0줄이라 본문은 읽지 않음), native/taide-native-terminal/tests/ 전체, native/taide-native-terminal/Cargo.lock 등 lock diff, 사양 문서 7절 전문, native/taide-remote-web/src의 다른 영역 파일(editor, git, settings 등)

### preview: 원격 미리보기: 이미지, DOM, 스프레드시트와 문서 파서 (lane I)

| id | 판정 | 심각도 | 분류 | 위치 | 제목 |
| --- | --- | --- | --- | --- | --- |
| preview-2 | confirmed | medium | overclaim | `native/taide-remote-web/src/remote-preview-tests.rs:327` | I3 QA가 말한 'CSV 바이트가 Cell 그리드로 디코드되는지' 확인하는 host 검사가 없고, 시트·발표 성공 경로는 검사가 전혀 없음 |
| preview-3 | confirmed | medium | spec-deviation | `native/taide-remote-web/src/remote-domains/preview.rs:533` | 시트·발표 항목이 저장·탭 재열기 뒤에도 갱신되지 않고 예산 없이 쌓이는데 I3 문서와 기능표 row 3에 기록이 없음 |
| preview-4 | confirmed | low | overclaim | `docs/quality-assurance/2026-12-04-native-lane-rw-preview-i3.md:56` | 파서를 UI crate로 옮긴 뒤 파서 검사(앱 tests/preview-spreadsheet-*.rs 등)는 실행하지 않았음 |
| preview-5 | confirmed | low | spec-deviation | `native/taide-remote-web/src/remote-domains/preview.rs:430` | 기존 base가 없을 때 base href를 원본 `new URL('.', sourceUrl)`(디렉터리)가 아니라 파일 URL로 둠 |
| preview-6 | confirmed | low | correctness | `native/taide-remote-web/src/remote-domains/preview.rs:655` | 같은 경로의 디코드가 두 번 겹치면 예산을 두 번 세고, 준비된 텍스처를 'cache is full' 실패로 덮어씀 |
| preview-7 | confirmed | low | security | `native/taide-native-ui/src/preview_spreadsheet_html.rs:239` | HTML 표 병합 탐색이 행 수의 세제곱 시간이라 작은 .csv/.xls 파일 하나로 원격 브라우저 메인 스레드가 수 분 멈춤 |
| preview-8 | confirmed | low | weak-test | `native/taide-remote-web/src/remote-preview-tests.rs:137` | '픽셀 예산' 검사가 실제로는 렌더러 변 길이 한계만 검사하고 64 MiB·128 MiB 예산 분기는 검사하지 않음 |
| preview-1 | uncertain | medium | overclaim | `native/taide-remote-web/src/remote-domains/preview.rs:1098` | PDF iframe은 sandbox가 없다고 적었지만 서버 응답 CSP가 문서를 sandbox로 만들어 Chromium 내장 뷰어가 막힐 가능성이 큼 |

보지 못한 파일: calamine 0.36.1, cfb 0.15.0, zip 2.4.2, quick-xml 내부의 잘못된 입력 처리(panic 여부), native/taide-native-app/src/preview_spreadsheet_surface.rs, preview_spreadsheet_cache.rs, preview_presentation_surface.rs, preview_presentation_cache.rs (변경 없음, 데스크톱 표면), native/taide-native-app/tests/ 파서 통합 검사 본문, 서버 file_read_raw의 크기 상한과 Binary 응답 경로, 브라우저 실기 동작(Chrome PDF 뷰어, srcdoc CSP 상속, SVG natural size). 실행 금지 조건이라 실행하지 않음

### followups-gateb4: followups-5 lane과 gate-b4 성능 계측 lane (b22c58fc..2143e41a)

| id | 판정 | 심각도 | 분류 | 위치 | 제목 |
| --- | --- | --- | --- | --- | --- |
| followups-gateb4-1 | confirmed | high | unwired | `native/taide-native-app/src/application.rs:1403` | scroll_frame이 위젯이 이미 소비한 smooth_scroll_delta를 프레임 끝에 읽어 편집기·탐색기·터미널 스크롤 표본이 거의 생기지 않음 |
| followups-gateb4-2 | confirmed | medium | spec-deviation | `native/taide-native-app/src/domains/explorer_search.rs:277` | setup.deferred_restore 경계가 Tauri와 달라 부팅 중앙값 비교가 native에 불리하게 치우침 |
| followups-gateb4-3 | confirmed | low | overclaim | `native/taide-native-app/src/perf_latency.rs:274` | 터미널 64KiB burst 중 입력 기준을 echo가 아닌 임의 출력으로 끝나는 통합 지표로 판정 |
| followups-gateb4-4 | confirmed | low | correctness | `docs/utils/2026-12-04-native-gate-b4-verdict.ts:597` | RSS 증가 판정이 7개 로그 중 앞의 3개만 보고 나머지 회차의 상승을 무시 |
| followups-gateb4-5 | confirmed | low | correctness | `native/taide-native-app/src/perf_latency.rs:299` | 5초 pending 정리가 finish_frame에서만 일어나 프레임이 없던 동안 묵은 터미널 입력이 claim되어 거대 표본이 됨 |
| followups-gateb4-6 | confirmed | low | regression | `native/taide-native-app/src/terminal_surface.rs:3149` | 게이트 off에서도 터미널 attach마다 latency_visibility 항목을 만들고 지우지 않아 계속 늘어남 |
| followups-gateb4-7 | confirmed | low | spec-deviation | `native/taide-native-app/src/explorer.rs:54` | 새 파일 만들기의 tree_reveal span이 layout_open_tab까지 포함 |
| followups-gateb4-9 | confirmed | low | weak-test | `docs/utils/2026-12-04-native-gate-b4-verdict.test.ts:249` | 중앙값·Tauri 최악 비교 검사가 7회 모두 같은 값을 넣어 통계 선택을 검증하지 못함 |
| followups-gateb4-10 | confirmed | low | weak-test | `native/taide-native-app/src/application-perf-local-tests.rs:333` | 메인 창 게이트 off 검사는 시작 시각이 없어 게이트와 무관하게 항상 통과 |
| followups-gateb4-11 | uncertain | low | spec-deviation | `native/taide-native-app/src/terminal_fonts.rs:260` | 굵은기울임 face가 없을 때 굵은 face+합성 기울임을 쓰지만 canvas/CSS 글꼴 매칭은 기울임 face+합성 굵기를 고름 |
| followups-gateb4-12 | uncertain | low | spec-deviation | `native/taide-native-app/src/perf_latency.rs:337` | scroll_frame은 vsync 대기를 포함한 프레임 간격이라 60Hz에서는 이상적 페이싱도 p95 16.7ms를 넘기기 쉬움 |
| followups-gateb4-8 | refuted | low | overclaim | `native/taide-native-app/src/perf_latency.rs:392` | debug 빌드는 TAIDE_PERF 없이도 기록기가 켜져 종료 때 실제 데이터 디렉터리에 native-latency.json을 씀 |

보지 못한 파일: docs/utils/2026-12-04-native-gate-b4-fixtures.ts, docs/utils/2026-12-04-native-gate-b4-verdict.test.ts 365행 이후(CLI 통합·formatReport), terminal_fonts.rs 테스트 모듈 560행 이후 대부분, 기능표 전체 diff(서식 변경 포함 96KB), handoff의 다른 영역 문서 갱신분, docs/quality-assurance/2026-12-03-native-lane-followups-5-editor-extract.md, 실행 검사(cargo/bun)는 규칙상 하지 않음

### settings: 원격 설정 (lane H)

| id | 판정 | 심각도 | 분류 | 위치 | 제목 |
| --- | --- | --- | --- | --- | --- |
| settings-1 | confirmed | low | correctness | `native/taide-remote-web/src/remote-domains/settings.rs:174` | 끊김 때 조회가 Closed 오류로 확정되고, 재연결 뒤에도 section 데이터를 다시 읽지 않아 실패 상태가 남음 |
| settings-2 | confirmed | low | weak-test | `native/taide-remote-web/src/remote-domains/settings.rs:753` | 다섯 section 조회 검사가 응답 디코드와 질의-응답 짝을 검증하지 않음 |
| settings-3 | confirmed | low | weak-test | `native/taide-remote-web/src/remote-domains/settings.rs:729` | 거부 toast 검사가 검사 안에서 만든 오류를 그대로 단언하고 실제 서버 오류 형태를 거치지 않음 |
| settings-4 | confirmed | low | unwired | `native/taide-remote-web/src/browser-application.rs:145` | Sections 경로의 설정 쓰기가 페이지 닫기 drain과 실패 보고에 포함되지 않음 |
| settings-7 | confirmed | low | overclaim | `docs/quality-assurance/2026-12-04-native-lane-rw-settings-h1.md:13` | QA 판정이 '원격 데이터로 보임'을 host 검사 3건이 확인한 것처럼 적음 |
| settings-5 | refuted | low | spec-deviation | `native/taide-remote-web/src/remote-domains/settings.rs:83` | macOS 브라우저에서도 `taide` 셸 명령 행을 항상 숨김(원본은 브라우저 platform으로 판정) |
| settings-6 | refuted | low | correctness | `native/taide-remote-web/src/remote-domains/settings.rs:501` | Sections의 settings_update 응답(Settings)을 버리고 settings:changed 이벤트에만 의존 |

보지 못한 파일: 실행 검사 일체(cargo/test 미실행, QA 문서의 60 통과·fmt·wasm check는 검증하지 못함), native/taide-remote-web/tests/browser-probe/src/settings-probe.rs, native/taide-remote-web/src/shell.rs와 browser-workbench.rs 전체(설정 이벤트 적용부만 확인), native/taide-remote-web/src/remote-surfaces.rs의 settings 연결 상세, LSP·AI·Sync·Plugins·Remote section 본문의 egui 그리기 상세(UI crate는 BASE 이후 변경 없음), docs/PROCESS.md와 기능표 전체(remote-settings-1 행만 확인), 브라우저 실기 항목(QA 6절)

### clippy-native: native clippy 경고 정리로 바뀐 코드의 동작 동등성 (62694902..9a10c051)

| id | 판정 | 심각도 | 분류 | 위치 | 제목 |
| --- | --- | --- | --- | --- | --- |
| clippy-native-1 | confirmed | low | rule-bypass | `native/taide-native-ui/src/editor_surface.rs:449` | HEAD에 영구 비컴파일 #[cfg(any())] 잔재 41곳(범위 밖 커밋 a9a52c87 도입) |

보지 못한 파일: cargo clippy/test/build 는 실행하지 않았습니다(지시). enum 크기 수치, 1016/1477/947 같은 통과 수, gate-1204b 결과는 문서 주장 그대로이며 직접 재현하지 않았습니다, HEAD 3b5fdeef 에서 9a10c051 이후 바뀐 코드(원격 웹 동결 해제, host gate 해소 등)는 cfg(any()) 검색 외에는 보지 않았습니다, native/vendor(vendored fork), native/taide-remote-web, native/taide-native-terminal·retained 소스(구간 diff 에 없음), ropey 의 Rope==String 비교 구현 등 외부 crate 의 정확한 PartialEq 구현은 소스를 열어 확인하지 않고 컴파일 통과(게이트 기록)에 의존했습니다

### moved-code: 앱에서 UI, emulator, model crate로 옮긴 코드의 충실도와 검사 보존

| id | 판정 | 심각도 | 분류 | 위치 | 제목 |
| --- | --- | --- | --- | --- | --- |
| moved-code-1 | confirmed | high | correctness | `native/taide-native-ui/src/terminal_surface.rs:379` | 비 mac 브라우저에서 Ctrl+문자가 터미널로 전달되지 않음 |
| moved-code-3 | confirmed | medium | overclaim | `docs/quality-assurance/2026-12-04-native-lane-rw-explorer-search-e3.md:17` | E3 문서가 symbol 모듈 이동과 검사 이동을 주장하지만 앱은 원본 복사본을 그대로 유지 |
| moved-code-4 | confirmed | low | weak-test | `native/taide-native-app/src/application-commands-tests.rs:712` | window reload 검사에서 팝업 닫힘 단언을 삭제해 Popup::close_all 회귀를 못 잡음 |
| moved-code-5 | confirmed | low | weak-test | `native/taide-native-app/src/application-file-loading-tests.rs:474` | 외부 삭제 검사의 '이전에 그려짐' 기준이 문서 스냅샷 확인으로 바뀌어 이후 부정 단언이 공허해짐 |
| moved-code-6 | confirmed | low | weak-test | `native/taide-native-app/src/search-panel-tests.rs:1` | 앱에 남은 검사 파일 3개(73건)가 모듈에 연결되지 않은 고아 파일 |
| moved-code-7 | confirmed | low | rule-bypass | `native/taide-native-ui/src/editor_surface.rs:449` | native-host 게이트 제거 중 `#[cfg(any())]`로 죽은 분기 48곳 남김 |
| moved-code-8 | confirmed | low | correctness | `native/taide-native-editor/src/find.rs:592` | wasm32 기본 시계가 항상 0이라 기본 진입점의 검색 제한 시간이 무효 |
| moved-code-2 | uncertain | medium | correctness | `native/taide-native-ui/src/terminal_surface.rs:369` | encode_event가 IME Commit 이벤트를 버려 한글 입력이 막힘 |

보지 못한 파일: cargo, bun, 테스트 실행(금지 규칙). 컴파일과 테스트 통과 여부는 직접 확인하지 못함, native/taide-remote-web 전체(원격 lane은 다른 영역)와 egui web의 IME·수정자 실제 이벤트(코드 의미만 근거), docs/quality-assurance/2026-10-09-native-function-matrix.md의 판정 대 코드 전수 대조, native/vendor 소스(구간 diff 비어 있음만 확인), 앱 terminal_surface.rs 본문 43건 검사의 단언 강도, git-scm.rs 2,100줄 본문의 나머지 UI 로직 동작(구간 diff상 경로·타입 치환만 확인)

### test-quality: 구간 전체의 규칙 우회와 검사 품질

| id | 판정 | 심각도 | 분류 | 위치 | 제목 |
| --- | --- | --- | --- | --- | --- |
| test-quality-1 | confirmed | critical | unwired | `native/taide-remote-web/src/browser-shell.rs:89` | 원격 검색 결과 채널 프레임이 소비자에 도달하지 않아 검색 기능 전체가 동작하지 않고 채널 id 도 충돌함 |
| test-quality-2 | confirmed | high | correctness | `native/taide-remote-web/src/explorer-ui.rs:374` | 탐색기 폴더 펼치기·접기·모두 접기·새로고침 응답 페이지가 버려져 화면이 갱신되지 않음 |
| test-quality-3 | confirmed | medium | correctness | `native/taide-remote-web/src/remote-domains/editor.rs:1775` | AI 인라인 완성에서 요청이 진행 중일 때 입력하면 마지막 디바운스가 사라져 새 요청이 나가지 않음 |
| test-quality-6 | confirmed | medium | rule-bypass | `native/taide-native-app/src/application-perf-local-tests.rs:185` | 성능 span 검사가 7회 재시도로 중복 기록을 가리고 gate off 검사는 고정 250ms sleep 후 0 을 단언 |
| test-quality-8 | confirmed | medium | rule-bypass | `docs/utils/2026-11-03-native-merge-gate.sh:36` | 병합 게이트가 앱 검사 실패 시 --test-threads=1 로 자동 재실행해 병렬 경쟁 실패를 통과로 바꿈 |
| test-quality-10 | confirmed | medium | correctness | `native/taide-remote-web/src/explorer-ui.rs:516` | fs:changed 마다 페이지를 지워 재조회가 끝날 때까지 탐색기가 빈 화면이 됨(검사가 이를 고정) |
| test-quality-4 | confirmed | low | weak-test | `native/taide-remote-web/tests/ai-d5.rs:78` | AI 검사가 이름이 말하는 revision 불일치와 원본 인자 모양을 실제로 검증하지 않음 |
| test-quality-5 | confirmed | low | rule-bypass | `native/taide-native-ui/src/editor_surface.rs:449` | cfg(any()) 로 컴파일에서 영구 제외한 죽은 코드 44곳을 새로 들여옴 |
| test-quality-7 | confirmed | low | weak-test | `native/taide-native-app/src/application-commands-tests.rs:712` | CI 실패를 통과시키려 단언을 지워 window.reload 와 파일 로딩 검사의 핵심 확인이 사라짐 |
| test-quality-9 | confirmed | low | weak-test | `native/taide-remote-web/tests/lsp-d4.rs:206` | LSP 위치 검사가 모두 커서 0 인 ASCII 문서만 써서 UTF-16 변환과 커서 반영을 검증하지 못함 |
| test-quality-11 | confirmed | low | weak-test | `native/taide-remote-web/src/remote-preview-tests.rs:90` | 미리보기 디코드 검사가 직접 만든 Decoded 를 단언하거나 실패 경로만 보고 성공 경로를 지나지 않음 |
| test-quality-12 | confirmed | low | weak-test | `native/taide-remote-web/tests/untitled-d2.rs:198` | untitled 쓰기 디바운스 검사가 이름과 달리 마지막 내용만 한 번 준비하는지 확인하지 않고 import 를 살리려 let _ 로 채움 |
| test-quality-13 | confirmed | low | rule-bypass | `native/taide-remote-web/src/browser-editor.rs:1394` | workbench.invoke 결과를 let _ 로 삼키는 곳이 12곳이며 상태는 이미 진행한 뒤라 전송 실패가 복구되지 않음 |
| test-quality-15 | confirmed | low | security | `native/taide-remote-web/src/channels.rs:67` | 채널 구독의 대기 맵과 end_index 에 상한이 없어 서버 index 가 크게 앞서면 메모리가 무제한 증가 |
| test-quality-16 | confirmed | low | security | `scripts/build-remote-web.ts:313` | --out 이 임의 절대경로면 확인 없이 rm -rf 로 통째 삭제함 |
| test-quality-17 | confirmed | low | overclaim | `scripts/package-native.ts:41` | 서명 정보가 없으면 태그 릴리스에서도 ad-hoc 서명 산출물이 실패 없이 올라감 |
| test-quality-14 | refuted | low | correctness | `native/taide-remote-web/src/remote-domains/git.rs:311` | detached HEAD 에서 branch 캐시를 지우지 않아 이전 브랜치 이름이 계속 표시됨 |

보지 못한 파일: docs/GUIDE.md, native/taide-remote-web/tests/files.rs, tests/browser-probe, src/remote-domains/{commands,settings,shell,terminal_agent,explorer_search}.rs, mirrors.rs, web-entry.rs, web-fonts.rs, canvas.rs, browser-workbench.rs 대부분, browser-application.rs, native/taide-native-ui 로 이동한 모듈(explorer, git-scm, search-panel, spreadsheet 파서 등)의 로직 동등성과 신규 UI 검사 대부분, native/taide-native-terminal emulator 분리, taide-native-editor/syntax 의 clippy 기반 리팩터링 동작 동등성(제거된 단언 70개는 맥락을 보고 기계적 변환으로 판단했으나 일부만 확인), e2e/, src/ 의 TS 변경(command-catalog.test.ts 외), crates/ 변경 본문, 나머지 QA 문서와 기능표 판정의 코드 대조, 새 코드 주석 금지 규칙: 추가된 줄에서 비 doc 주석 0건(rg 로 확인), 그래서 별도 finding 없음

### ci-release: CI, release 서명·공증, 게이트 script, 검사 격리 변경

| id | 판정 | 심각도 | 분류 | 위치 | 제목 |
| --- | --- | --- | --- | --- | --- |
| ci-release-1 | confirmed | medium | rule-bypass | `docs/utils/2026-11-03-native-merge-gate.sh:38` | 게이트가 앱 검사 실패를 --test-threads=1 재실행으로 덮어 통과시킴 |
| ci-release-2 | confirmed | medium | overclaim | `docs/quality-assurance/2026-12-04-native-ci-native-job-first-run.md:37` | QA 문서의 재시도 안전성과 31-B2 complete 판정이 코드·자기 기록과 맞지 않음 |
| ci-release-6 | confirmed | medium | correctness | `.github/workflows/release.yml:342` | release job이 두 artifact를 같은 dist-release에 받아 dmg의 SHA256SUMS.txt를 native 것으로 덮어씀 |
| ci-release-4 | confirmed | low | weak-test | `native/taide-native-app/src/application-commands-tests.rs:712` | window reload 검사에서 popup 사전·사후 단언을 삭제해 Popup::close_all 동작을 더는 검증하지 않음 |
| ci-release-7 | confirmed | low | security | `.github/workflows/release.yml:253` | native job이 서명·공증 secret을 GITHUB_ENV에 써서 서드파티 빌드 스크립트까지 노출 |
| ci-release-8 | confirmed | low | security | `.github/workflows/release.yml:279` | native job이 서명 키체인과 p12 파일을 정리하지 않음 |
| ci-release-9 | confirmed | low | unwired | `docs/utils/2026-11-03-native-merge-gate.sh:65` | 게이트가 taide-native-retained의 테스트를 실행하지 않음 |
| ci-release-10 | confirmed | low | rule-bypass | `docs/utils/2026-11-03-native-merge-gate.sh:55` | taide-remote-web과 browser-probe에는 clippy -D warnings와 fmt 검사가 없음 |
| ci-release-11 | confirmed | low | weak-test | `native/taide-native-app/src/editor-completion-emmet-consumer-tests.rs:134` | emmet 검사 '격리'용 emmet_enabled = true 한 줄이 기본값과 같아 아무것도 격리하지 않음 |
| ci-release-12 | confirmed | low | weak-test | `src/shared/lib/command-catalog.test.ts:99` | perf gate 누수를 원인 파일이 아닌 소비 검사에서만 막음 |
| ci-release-13 | confirmed | low | spec-deviation | `scripts/package-native.ts:31` | Developer ID 서명 단계가 들어왔지만 LSMinimumSystemVersion은 10.13 그대로이고 HANDOFF는 11.0이라고 적음 |
| ci-release-14 | confirmed | low | overclaim | `docs/deployment.md:39` | 배포 정본 문서가 ci.yml native job, to_rust_native 트리거, release native job을 반영하지 않음 |
| ci-release-3 | uncertain | low | correctness | `native/taide-native-app/src/domains/explorer_search.rs:885` | 닫힌 프로젝트로 늦게 도착한 탐색기 응답이 캐시를 다시 채우고, forget 두 경로의 정리 범위가 다름 |
| ci-release-5 | refuted | low | weak-test | `native/taide-native-app/src/application-file-loading-tests.rs:474` | 파일 관찰 실패 검사의 첫 페인트 사전조건을 문서 내용 확인으로 바꿔 이후 음성 단언이 무의미해짐 |

보지 못한 파일: 실제 CI 실행 로그와 run 47355170383, 47336693151, 47365104201 결과 (네트워크·gh 미사용), cache-warm.yml, docs/quality-assurance/2026-12-04-native-lane-*.md 와 기능표 (이 영역 밖), cargo, bun 실행에 의한 검사 결과 (지시에 따라 실행하지 않음), build-remote-web.ts의 build·verify 본문 (140행 이후), egui Popup 메모리가 CI에서 한 프레임 뒤 닫히는 원인 (egui 소스 미확인)
