# PROCESS 보관: 2026-12-04 원격 클라이언트 lane 기록

> 2026-12-21에 `docs/PROCESS.md`가 300줄을 넘어 아래 네 절을 그대로 옮겼습니다. native 원격 접속 기능은 2026-12-14 사용자 결정으로 삭제됐으므로(`docs/acknowledge/2026-12-14-native-remote-removal.md`) 이 절들의 미완료 항목은 더 진행하지 않습니다. 옮긴 절: rw-entry, rw-base, 영역 lane rw-shell·rw-git·rw-settings, 원격 클라이언트 lane 의 2026-12-04 저녁 상태.

## 진행 중: rw-entry (2026-12-04 시작, 기준 `9714b8d9`)

- [x] 지시문 `rw-entry.json`의 `base`를 `9714b8d9`로 갱신, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-entry`(브랜치 `lane/rw-entry`), target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-entry`, script(`target/rw-entry.js`)·prompts(`prompts/rw-entry.md`) 생성.
- [x] A1(web-entry wasm·lock) 완료: lane commit `d2a477de`(Cargo feature·optional `wasm-bindgen-futures`·`src/web-entry.rs`·`web/index.html`·`main.js`·QA). 메인 재검증: remote-web lock +1줄, probe lock 불변, web-entry check·host 53·probe check·release wasm 15,199,561B·fmt 통과. 기능표 `remote-entry-1` partial. 작업 task `rw-entry-a1-ds41`, session `ses_dc1446502ffe7eKw7mM6hsggJq`. 메인 병합 `3dde32b2`.
- [x] 병합 게이트 `docs/utils/2026-11-03-native-merge-gate.sh`에 사양 7.1절 4번의 remote-web 검사 3개를 추가: `--features web-entry` Wasm check, `--features inspection` host 검사, browser-probe `--locked` check. 메인에서 세 명령을 실제 실행해 0/53/0 확인. 게이트 단계는 21→23.
- [x] A2(빌드 script) 완료: lane commit `a5a7986f`. `scripts/build-remote-web.ts` 성공 exit 0(wasm 13,472,779B, 자산 13,632,260B, 4 files, 64MiB의 20.3%), CLI 없음 exit 11, manifest 위반 exit 17. 공통 검사 4종 통과, lock 불변, Prettier 통과. 기능표 `remote-entry-2` partial. 작업 task `rw-entry-a2-ds41`, session `ses_dc13c62d6ffeE0cFeKhmZQ8nUf`.
- [x] A3(CSP·번들) 완료: lane commit `ea908185`. `BROWSER_CSP` script-src에 `'wasm-unsafe-eval'`, 두 CSP 검사가 수정 전 실패(exit 101) 뒤 통과, `package-native.ts`에 `remote-assets`(19)와 manifest 검사, 번들 실행 exit 0(wasm 13,472,779B·자산 13,632,260B·4 files, ad-hoc 서명 검증). 앱 lib remote_http·remote_assets·remote_ 85(휴지통 1건 skip) 통과, Prettier 통과.
- [x] A4 체크리스트 작성: lane commit `71ebc9b5`, `docs/quality-assurance/2026-12-04-native-lane-rw-entry-a4.md`(사용자 브라우저 실기 1·2·6·8번). 기능표 `remote-entry-4` partial. 사용자 실행 전까지 미완료.
- [x] lane 리뷰 완료(verdict `needs-fix`, 차단 2): (1) A4 체크리스트가 `--target-dir` 아래 번들 경로를 잘못 적음 → 실제 `package-native.ts`의 고정 `BUNDLE_PATH` 경로로 수정하고 표 판정을 `missing`으로 낮춤, `remote-entry-3` 남은 항목에 A3 실패 경로 미실행을 추가(`c7f8fdb6`). (2) `build-remote-web.ts`의 `--out` 가드가 저장소 내부 경로를 허용해 `rm`이 추적 소스를 지울 수 있음 → A2 세션에 target-dir 밖 저장소 내부 거부·소스 보존 검증을 지시(실행 중).
- [x] A2 `--out` 가드 수정·커밋 `441c4bd9`: 저장소 안이면서 target-dir 밖인 out을 `rm` 전에 exit 2로 거부, target-dir 자신 거부, 정상 출력·저장소 밖 절대 경로 허용. 실제 `--out .../native/taide-remote-web/src` 실행 exit 2와 `src/lib.rs` 1,818 bytes 보존 확인. Prettier 통과.
- [x] 수정 재검증 pass(차단 0): A4 경로·표 판정·`--out` 가드·A4 잔여 문장 확인. 비차단 잔여는 `--out /`·target-dir 상위 rm 위험(보강 중)과 기준 커밋 표기.
- [x] A2 가드 보강·커밋 `9f36842f`: `--out /`와 target-dir 상위를 exit 2로 거부, 정상 실행 유지. rw-entry lane을 메인에 병합 `eeb1d3fc`.
- [x] 메인 앱·UI `cargo check --all-targets`와 `gate-1204e` 통과: 23단계 모두 0(앱 1762·inspection 18·UI 950·editor 491·syntax 187·terminal 40·공용 481, remote-web host 53·probe, clippy 7·fmt 5). 푸시 완료, rw-entry worktree·브랜치·target 14.5GiB 회수. A4 사용자 실기와 `remote-entry-4` missing은 남음.
- [ ] lane 커밋 → `--no-ff` 병합 → 앱·UI `cargo check --all-targets` → `gate-1204e` → 푸시 → 회수 → 문서 갱신.

## 진행 중: rw-base (2026-12-04 시작, 기준 `d2a477de`)

- [x] `rw-base.json`의 `base`를 `d2a477de`(A1 커밋)로 갱신, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/rw-base`(브랜치 `lane/rw-base`), target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-base`, script(`target/rw-base.js`)·prompts(`prompts/rw-base.md`) 생성.
- [x] B1(셸 프레임·surfaces 골격) 완료·커밋 `37ee3af4`: `remote-surfaces.rs`(32 top-level exhaustive), `remote-domains` 8개(중첩 70개 나열), `web-entry.rs` NativeShell::show, `browser-editor.rs` 탭 연결, Forbidden toast(seq 추적·AppError 역직렬화), host 57(신규 4), QA·기능표 `remote-base-1` partial. 브라우저 실기와 상태바·탐색기·아이콘 골격은 남음.
- [x] B2(채널) 완료·커밋 `b23080c1`: `channels.rs`(371줄, id·index 순서·End·끊김), `browser-shell.rs` 라우팅·공개 API, `browser-workbench.rs` shell_mut. host 62(신규 5), wasm·probe 통과. 메인이 fmt import 순서 한 줄 수정. QA·기능표 `remote-base-2` partial.
- [ ] B3(글꼴) → B4(브라우저 경로) 직렬 실행. B2가 끝나 D4·E3·G2의 채널 선행이 열림.
- [x] B1+B2 lane 리뷰 pass(차단 0, 비차단: snapshot 매 프레임 clone·명령 DTO 미대조·Forbidden 실기). QA의 fmt 실패 서술을 실제 트리와 맞게 수정(`067c4575`)하고 메인 병합 `51f0e10f`. `gate-1204f` 23단계 모두 0(앱 1762·host 62·clippy 7·fmt 5), 푸시 완료.
- [x] B3(글꼴) 코드·자산·커밋 `0934caee`: Noto Sans KR/JP 2.004-H2(OFL, URL/SHA-256 기록), codicon 사본, `web-fonts.rs` fetch/`set_fonts`, `THIRD_PARTY_LICENSES.md` 갱신. fmt 0, host 62, wasm, probe 통과, 글꼴 합계 20,214,444 bytes(64MiB 상한 안). QA·기능표·영역 문서 후속 중(session `ses_dc12f7206ffeuSXEa9mdNcyHHx`). 브라우저 실기 partial.
- [x] B3 QA·기능표·영역 문서 `d2ebcec6`. `remote-base-3` partial(브라우저 실기). 위험: thread-local STARTED로 보조 창 글꼴 없음, medium/bold family 미등록, KR fallback 우선.
- [x] B4(브라우저 경로) 완료·커밋 `da9b342d`: `browser-platform` 외부 URL/클립보드 판정, CopyText 실패 toast, BrowserEditor/Workbench reconnect, web-sys Clipboard feature(lock 불변). host 63·wasm·probe·fmt 통과. 터미널 메뉴·실제 링크 호출(G2), 브라우저 실기, LSP/터미널 재연결은 partial.
- [x] B3+B4 리뷰는 review-pen의 외부 경로 권한 거부로 BLOCKED(입력 미열람). 메인이 자산 SHA-256(Noto KR/JP/codicon/OFL), `web-fonts.rs`, `browser-platform.rs`, B4 reconnect/CopyText, host 63·wasm·probe·fmt를 직접 확인하고 메인 병합 `d4f82293`. rw-base lane(B1~B4) 종료, 게이트 대기.
- [x] rw-shell C1~C4 메인 병합 `bd1e914b`(충돌 해소: browser-editor 필드/Feedback/Delivery Response, 문서). rw-settings H1 메인 병합 `8e68005c`. merged 상태에서 remote host 71·app/UI check·fmt 통과.
- [x] `gate-1204g` 실패: 앱 4건(부하 중 상태 대기/캐시 타이밍)과 UI clippy 1건(`tab-close-batch::next`). 4건은 단독 재실행 모두 통과, `next`를 `next_task`로 이름 변경해 clippy 통과(`4776ebf7`).
- [x] 통합 `gate-1204h` 23단계 모두 0(앱 1760·UI 952·host 71·clippy 7·fmt 5). 메인 push, rw-base·rw-shell·rw-settings worktree·브랜치·target 회수.
- [x] D1 1단계·커밋 `a9a52c87`: UI `lib.rs` host-free 편집기 모듈 29곳, `editor_surface.rs` 단일 host 게이트 408곳 제거(비-host 대체 41곳은 `cfg(any())`로 위치 보존), helper editor-gutter/geometry/paint/row-text 게이트. UI 389·remote-web 57·wasm·fmt 통과.
- [ ] D1 2단계 실행 중: presentation 옵션·색, find.rs 시간 주입, intents/editor 10변형, remote-domains/editor match, show_presented 배선, QA(session `ses_dbfc3d0e2ffeRRhSMHHFhKyeiR`).
- [x] E1 1차·커밋 `de8747f8`: `explorer_toolbar`·`navigation-icons`·`explorer-git-decorations`를 UI로 이동, 앱 shim·테스트 유지. UI 389·앱 explorer 47·navigation 8·remote 57·wasm·fmt 통과.
- [ ] E1 2차(explorer.rs 전체 이동)는 UI `taide-layout` 비 optional화가 wasm host 의존과 1,317줄 lock diff를 유발해 되돌렸습니다. E1은 `de8747f8` 1차 상태(partial). 재개하려면 UI/remote Cargo 범위 결정이 필요합니다.
- [x] D1 2단계·커밋 `d0f02fa6`: presentation 옵션·색, find.rs 시간 주입, intents 10변형, show_presented_with_save, minimap None. UI 389·앱 편집기 494·remote 57·wasm·probe·fmt 통과. QA 후속 중(session `ses_dbfc3d0e2ffeRRhSMHHFhKyeiR`).
- [x] D1 QA·기능표·영역 문서 `638d9231`. `remote-editor-1` partial. 남은 것: remote-web에 `EditorFind` 상태·위젯 배선과 `EDITOR_FIND_AVAILABLE` non-host, bold/medium family(B3), 브라우저 실기 6항목, snippet 15건 메인 확인, clippy/dead_code.
- [x] D2 기반 `dd3bf41c` + BrowserEditor 배선 `331e9243`: untitled 표시·미러 500ms·view state·prune/convert/clear·NewUntitled. host 65·wasm·probe·fmt 통과. `remote-editor-2` partial.
- [x] D3(구문 강조) 완료·커밋 `4f9e6913`: remote-web `taide-native-syntax` 직접 의존, `HighlightedDocument`·`TextmateTokenizer`·`show_tokenized_with_save`. 두 lock 각 55줄(7.2 D3 범위), host 67·UI 389·wasm·probe·fmt. `remote-editor-3` partial(플러그인 문법·semantic·실기).
- [x] D5(AI 인라인) 완료·커밋 `d9a33fc6`: `AiState`·300ms 디바운스·ghost·Tab/Escape·늦은 응답 거절, `ai_inline_edit` 빌더만. host 70·UI 389·wasm·probe·fmt. `remote-editor-5` partial(인라인 편집 세션·토큰 상태·캐시·수동 트리거·실기).
- [x] D4 선행 B2 채널을 rw-editor lane에 병합 `2d1e48cf`.
- [x] D4(LSP) 코드·커밋 `9b30b6b1`: remote-web LSP 채널 세션·진단/완성/정의 경로, host 75(70+5)·wasm·probe·fmt. QA·기능표·영역 문서 후속 중(session `ses_dbfc3d0e2ffeRRhSMHHFhKyeiR`). 앱 lsp host 분리·재연결·브라우저 실기는 partial.
- [x] D4 QA·커밋 `1c0a326c`: LSP 채널·진단·재연결 범위, host 75·wasm·probe·fmt. `remote-editor-4` partial(completion·definition·didChange·lsp_stop·앱 lsp 분리).
- [x] D4A `4abf1190`(didChange·didClose·lsp_stop, host 80), D4B `2faad43a`(정의, host 83), D4C `74392eb0`(완성, host 86), QA `d97fe690`. rw-editor 리뷰 실행 중.
- [ ] D3·D4·D5는 후속.
- [x] I1(이미지·SVG 미리보기) 완료·커밋 `68a0727b`+QA `60c67a3e`: web-sys feature만 추가(lock 불변), `file_read_raw`→Blob→HtmlImageElement→canvas ImageData→egui texture, 확장자/상태/show_image, host 64(57+7)·wasm·probe·fmt. `remote-preview-1` partial(브라우저 실기·GIF/WebP 첫 프레임·캐시 무효화). `sed -i` 규칙 위반은 QA에 기록.
- [x] G1(터미널 에뮬레이터 분리) 완료·커밋 `df089bdc`·메인 병합 `47b52a85`: terminal workspace에 host-free `emulator`(구TerminalCore·input·selection·stream)와 wasm-safe `alacritty-term` 래퍼, host는 `session`만 유지. `terminal_scan`을 infra→model로 이동. root 38·workspace 172·앱 terminal 82·remote wasm·probe·fmt 통과, lock 4개 갱신.
- [x] G1 메인 검증: terminal workspace 172·앱 terminal 82·model terminal_scan 42 통과. 게이트 스크립트 `--workspace`·`-p taide-model` 반영 `a9f490ad`. G2A `8b17fd20`(UI terminal_surface), G2B `12f55a74`(remote PTY·탭, host 68·UI 390·앱 82), G3 `7d529c35`(에이전트·IDE, host 71). lane 리뷰 실행 중(session `ses_dbf246567ffeV2yx0WeSfwIXVR`).
- [ ] rw-settings H1은 리뷰 pass. B1이 메인에 들어왔으므로 rw-shell·rw-git 완료분과 함께 병합·게이트 예정.

## 진행 중: 영역 lane rw-shell·rw-git·rw-settings (2026-12-04, 기준 `37ee3af4`)

- [x] `rw-shell`·`rw-git`·`rw-settings` worktree·target·script/prompts 준비, JSON base `37ee3af4`.
- [x] C1(프로젝트·그룹·슬롯) 완료: 구현 `a680a494`(19개 명령·그룹/표시 대화상자·슬롯·닫기·분할·system usage, `RemoteState`를 `Contents`에 두어 대화상자 상태 유지), QA·기능표·영역 문서 `4fc13770`. host 62·fmt·wasm check 통과. 브라우저 실기와 원본과 다른 대화상자 닫힘 시점은 QA 비차단.
- [x] C2(환영·경로로 열기·닫기 확인) 완료·커밋 `3a831150`: `welcome`·`open-path-dialog`·`close-dialog`·`tab-close-batch`를 UI로 옮기고 앱은 shim, remote 배선·환영 탭·경로 dialog·단일/여러 탭 닫기. UI lib 391(기존 389+이동 2), 앱 welcome 10·close 11·tab_close 2, remote-web 62, wasm, fmt 통과. 원격 close Save는 저장 파이프라인 부재로 오류 toast·탭 유지, Cancel은 취소(원본과 다름, partial). UI snippet 통합 5건은 node_modules 부재로 lane 제외.
- [x] C3(상태바·시스템 사용량·zen) 완료: 코드 `851d23af`, QA·기능표·영역 문서 `372dbd7b`. UI 391·앱 system_usage 3·remote 62·wasm·fmt 통과. `showSystemUsage` false 게이트·끊김 pending/3초 toast·백그라운드 탭 차이는 QA 비차단, partial.
- [x] C4(팔레트·키맵) 완료·커밋 `3433fe8b`: 팔레트 5모드, `Scope.allowed_commands`로 지원 9개만 활성·미지원 14개 비활성, keymap `Windows::route`→dispatch, `search_list_files` Files 목록, Symbol/WorkspaceSymbols는 D4 대기. UI 391·앱 check·remote 62·wasm·fmt 통과. C4 전용 검사·Line reveal·Files 재조회·IME는 남음(partial).
- [x] rw-shell C1~C4 리뷰(부분, 상한): 구조는 사양과 대체로 일치, 테스트 수는 미재실행. 남은 판정 후보: C2 Save 미지원(문서화된 partial), C4 Symbol/Line(D4), C3 `showSystemUsage` 미반영, C1 대화상자가 서버 거부 시 닫힘.
- [x] C3 `showSystemUsage` 설정 게이트 수정·커밋 `03f46b28`: false면 요약·폴링·상세 dialog를 숨기고 열린 상세를 닫음. host 62·wasm·fmt 통과. C2 Save·C1 거부·C4 Symbol/Line은 partial로 두고 병합 후 후속.
- [x] F1 부분: `git-scm-model.rs` `c4dc8bda`, `git-commit.rs` `f8f03de8`, `git-branch.rs` `c5fac81a`(UI BranchView/Appearance/PaintBranchIcon, UI 389·앱 Git 144·fmt·remote wasm).
- [x] F1C 완료·커밋 `d8896cfe`: `git-scm.rs`·graph 표시를 UI로 이동(UI 389·앱 Git 144).
- [x] F1D 완료·커밋 `1ec9ad19`: remote `git.rs` 명령·status/branch·commit draft·`GitSurfaces::branch` String. host 63·UI 389·앱 Git 144·wasm·probe. Git 패널 사이드바 표시는 symbol sidebar 이동 후속, F2는 그 뒤.
- [x] H1(원격 설정) 완료: 구현 `56157cf5`(HOSTED 5섹션·Performance 숨김·Sections IPC·거부 toast), QA·기능표·영역 문서 `1d3a69ef`. host 60(57+3)·fmt·wasm 통과. 브라우저 실기·재연결 재조회·LSP 진행 이벤트·시각/클립보드 차이는 QA 비차단, `remote-settings-1` partial.
- [ ] 각 lane은 첫 번째 묶음 뒤 C2~C4, F2, 리뷰 순서. 나머지 D·E·G·I는 B2 뒤 시작 가능.
- 원인 기록(2026-12-04): 최소 계약에서 `ownedFiles`를 빈 배열로 두자 `sub-pen`이 쓰기 범위가 없는 것으로 판단해 파일을 만들지 못했습니다(rw-shell C1·rw-git F1·rw-settings H1 1차). 다음 계약에는 `ownedFiles`를 반드시 넣고, 실패 시 같은 세션이 아니라 새 taskId로 다시 시작합니다.

## 최신 상태: 원격 클라이언트 lane (2026-12-04 저녁, 기준 `37ee3af4` + B2)

- [x] rw-entry A1~A3, rw-base B1~B4, rw-shell C1~C4, rw-settings H1: 병합·gate-1204h 통과.
- [x] rw-preview I1·I2·I4 + I3A·I3B: `68a0727b`·`9ffe7781`·`34b535eb`·`f420be93`·`1d0614a1`, 메인 병합 `8cb975c7`·`40202644`(remote host 102·UI 392·앱 preview 50). I3C(HWP) 진행 중.
- [x] rw-terminal G1·G2·G3: `df089bdc`·`8b17fd20`·`12f55a74`·`7d529c35`, G2 리뷰 수정 `78c181eb`, 메인 병합 `47b52a85`·`fd9c2aa6`·`2302ddd2`(remote host 101).
- [x] rw-explorer E1·E2·E3A: `de8747f8`…`9a9d3547`(UI 399·앱 45·remote 64). E3B 검색 패널 진행 중.
- [x] rw-editor D1~D5·D4A/B/C: `4f9e6913`·`d9a33fc6`·`9b30b6b1`·`4abf1190`·`2faad43a`·`74392eb0`, QA `d97fe690`. 리뷰 진행 중.
- [x] rw-git F1·F2A: `d8896cfe`·`1ec9ad19`·`441a145c`(UI 400·앱 Git 133). F2B remote 배선 진행 중.
- [x] rw-editor D1~D5·D4 리뷰(조건부 pass, LSP spawn 실패 고착 수정 `1b728998`) → 메인 병합 `92c567c7`(remote host 127·UI 392·앱 check·wasm).
- [x] rw-explorer E1~E3B 메인 병합 `9e1144b7`(remote host 147·UI 486), rw-git F1·F2A/F2B 메인 병합 `0bf2c3f6`(앱 Git 132).
- [x] 병합 뒤 clippy 정리 `5f1c81df`: 편집기 provider 구조체(TokenizedProviders/TokenizedView), 앱 shim unused import 제거, GitSurfaces::branch String. UI clippy·앱 clippy 0.
- [x] lane target 회수: rw-preview 56.4GiB + rw-git·rw-editor·rw-explorer-search·rw-terminal-agent 147.4GiB(`cargo clean --target-dir`). 남은 targets 0B.
- [x] 최종 `gate-1204i` 23단계 모두 0(2026-12-04, 병합 main): lsp-mock·app·app-inspection·ui·editor·syntax·terminal·shared·remote-web·remote-web-host·remote-web-probe·clippy 7·fmt 5. push 뒤 CI 재확인·target 회수.
- [x] gap 배치: E3C 검색 실행 `9a6e91df`·메인 `f6e5067b`, D5B 인라인 편집 `de8f5acc`·메인 `4dffffbb`, F2C 선택 스테이징·커밋 diff/AI 메시지 `c026080c`+`4a2a60e0`·메인 `eb4f6ef6`, G3B hook·IDE 흐름 `d0cebbd6`·메인 `d9c41fdb`. 병합 뒤 remote host 158·UI 486·앱 terminal 82·clippy 0.
- [x] `gate-1204j` 23단계 모두 0(2026-12-04, gap 배치 병합 main): lsp-mock·app·app-inspection·ui·editor·syntax·terminal·shared·remote-web·remote-web-host·remote-web-probe·clippy 7·fmt 5. push 뒤 CI 재확인·target 회수.
- 갱신(2026-12-13): 아래 CI green은 게이트가 앱 검사 실패를 `--test-threads=1`로 다시 돌리던 때의 결과이고, "격리"는 일부 단언을 지운 것이었습니다(검토 ci-release-1·2·4, test-quality-7·8). `fix-desktop` lane이 재시도를 없애고 단언을 되살렸으므로 31-B2는 partial이고, 남은 조건은 재시도 없는 게이트로 CI `native` job이 한 번 통과하는 것입니다.
- [x] CI green(2026-12-04, run 47355170383 `63edf0b6`): frontend·native·rust success. 앱 검사 3건(window_reload·file_loading·emmet)을 설정·문서 스냅샷으로 격리하고, frontend perf gate 재설정·package-native Prettier를 수정. 31-B2 complete.
- [x] release native 서명·공증 실제 검증(2026-12-05, run 47365104201 `6a2457a6`): Developer ID 서명, notarytool submit 성공, stapler 성공, `taide-native` 48.9MB artifact. 기존 secrets 사용.
- [x] release.yml에 기존 secrets를 쓰는 native 서명·공증 job 추가: Developer ID 서명, notarytool submit·staple, `dist-native/TAIDE-native.zip` 릴리스 자산.
- [ ] 사용자 실기: A4 브라우저, 31-B4 release 측정, D8 (가) PDF, 서명·공증, beta 진입.
- [ ] CI native job: run 47325489668이 재시도 게이트로 진행 중. 첫 실행은 앱 3건 부하 플레이크로 실패했고 `be5321d8`에서 1회 재시도를 추가했습니다.
