# TAIDE 아키텍처

> 최종 갱신일: 2026-12-22. 시스템 구조의 정본입니다. 상태 소유권 원칙은 `docs/adr/0004-rust-owned-state.md`, 영속 데이터는 `docs/data-model.md`, 기능별 동작은 `docs/features/*.md` 에 있습니다.
> 2026-12-22 까지 1~8절에 있던 Tauri + React 구조는 `docs/history/2026-12-22-architecture-tauri-react.md` 로 옮겼습니다. 공용 crate 주석과 다른 문서가 가리키는 절 번호(2.1~2.3, 3, 3.1, 6.3, 7)는 같은 주제를 그대로 가리킵니다.
> 앱 crate 안에서 새 기능을 연결하는 자세한 순서는 `docs/handoff/native-completion/03-architecture.md` 에 있습니다.

## 1. 전체 구조

TAIDE는 macOS용 Rust 단일 프로세스 앱입니다. 화면(egui)과 도메인 코어가 같은 프로세스 안에서 함수 호출과 채널로 통신하므로 IPC 직렬화 경계가 없습니다.

```
native/taide-native-app  →  native/taide-native-{ui,syntax,terminal}  →  native/taide-native-editor  →  crates/taide-model
          └────────────→  crates/taide-runtime  →  crates/taide-<도메인>  →  crates/taide-infra  →  crates/taide-model
```

- **공용 코어(`crates/`)**: 프로젝트, 레이아웃, 파일, Git, LSP, 터미널, 설정 같은 도메인 상태의 단일 출처이고 PTY, 자식 프로세스, 파일 워처 같은 시스템 자원을 소유합니다. egui를 모릅니다.
- **화면(`native/`)**: 상태를 그리고 입력을 명령으로 바꿉니다. 도메인 상태를 따로 만들지 않으므로, 앱을 다시 켜면 코어가 저장한 상태에서 화면 전체가 복원됩니다.

Cargo workspace는 여러 개입니다. 루트 `Cargo.toml`은 `crates/*`를, `native/` 아래의 crate는 각자 자기 workspace와 `Cargo.lock`을 가집니다.

## 2. 공용 코어(`crates/`)

전체 멤버의 정본은 루트 `Cargo.toml`입니다.

| crate | 책임 |
| --- | --- |
| `taide-model` | ID, `AppError`, `AppEvent`, 도메인 사이에 오가는 자료형, `AppPaths` |
| `taide-infra` | 외부 자원 어댑터: PTY, 자식 프로세스, 워처, 원자적 쓰기, Keychain(`secret.rs`), 휴지통, 압축 해제, 경로 봉쇄(`root_guard.rs`), 비밀 가리기(`redact.rs`), 계측(`perf.rs`) |
| `taide-runtime` | 조립과 공개 action: `AppServices`, `AppState`, `TaskSupervisor`, `EventSink`·`PlatformServices` 포트, 도메인별 `*_actions.rs`, 종료 정리(`exit_drain.rs`) |
| `taide-project`, `taide-layout`, `taide-window` | 프로젝트 목록과 그룹, 탭·분할 트리, 창 상태 |
| `taide-file`, `taide-tree`, `taide-search` | 파일 읽기·저장·미러, 탐색기 트리, 텍스트 검색과 파일 색인 |
| `taide-git` | libgit2 기반 Git 상태·diff·커밋·브랜치·stash |
| `taide-lsp`, `taide-snippet`, `taide-ai` | 언어 서버 설치·감지·프로세스, 스니펫, AI 완성·편집·커밋 메시지 |
| `taide-terminal`, `taide-task`, `taide-agent`, `taide-ide`, `taide-notification` | 셸 환경과 세션 저장소, 태스크 감지, 에이전트 감지와 hook, Claude Code IDE 연동, 알림 규칙 |
| `taide-settings`, `taide-theme`, `taide-locale`, `taide-font`, `taide-plugin`, `taide-vsix`, `taide-sync` | 설정, 테마와 변환, 문자열 카탈로그, 글꼴 목록, 선언형 플러그인, VSIX 가져오기, Gist 동기화 |
| `taide-system`, `taide-app` | 시스템 사용량, 앱 파일과 계측 스냅샷 |
| `taide-cli` | `taide` 명령줄 도구. 번들의 `Contents/MacOS/taide-cli` |
| `taide-remote`, `taide-remote-wire` | 원격 접속 서버의 규칙과 자료형. 앱에는 원격 접속 기능이 없습니다(`docs/acknowledge/2026-12-14-native-remote-removal.md`) |

지킬 규칙은 다음과 같습니다.

- `taide-model`과 `taide-infra`는 도메인 crate를 의존하지 않습니다.
- 도메인 crate는 규칙과 저장을 맡고, 여러 도메인을 엮는 일은 `taide-runtime`의 action이 맡습니다. 도메인끼리의 의존은 Cargo manifest에 있는 것(`taide-settings` → `taide-theme`, `taide-sync` → `taide-settings`·`taide-theme`·`taide-locale`, `taide-ide`·`taide-window` → `taide-layout`, `taide-app` → `taide-ai`, `taide-remote` → `taide-locale`)뿐입니다.
- OS에 닿는 동작은 포트로 주입합니다. 제품은 실제 구현을, 검사는 가짜 구현을 넣습니다(`SecretStore`, `Trash`, `PlatformServices`, `EventSink`).

### 2.1 스레딩 모델

- UI 스레드 하나가 egui 프레임을 그립니다. 파일·Git·네트워크 작업은 UI 스레드에서 실행하지 않습니다.
- `main.rs`가 만든 Tokio multi-thread runtime을 `TaskSupervisor`(`crates/taide-runtime/src/task_supervisor.rs`)가 감독합니다. 비동기 작업은 `spawn_transient`, libgit2 호출이나 대형 파일 IO 같은 블로킹 작업은 `run_blocking_result`로 실행합니다. 감독 밖에서 `tokio::spawn`이나 `std::thread::spawn`을 새로 쓰지 않습니다. 종료 때 기다리지 못하는 작업이 생기기 때문입니다.
- `AppState` 잠금은 짧게 쥡니다. 잠금 안에서 IO를 하지 않습니다. 상태를 바꾸는 action은 `begin_mutation`으로 직렬화합니다.
- PTY 리더와 LSP 입출력은 세션의 소유자가 종료를 추적합니다. 워처는 notify debouncer의 전용 스레드를 쓰고, `WatcherHandle`의 Drop이 중지를 예약하면 `WatcherStopTracker`가 callback 반환과 스레드 종료까지 추적합니다.

### 2.2 성능 계측(`taide_infra::perf`, 상주)

사용법과 항목 표는 `docs/debugging.md` 4.1절에 있습니다.

- 프로세스 전역 레지스트리 하나(`perf::global()`)를 어느 코드에서나 `perf::span()`으로 씁니다.
- 릴리스 빌드에도 들어갑니다. 꺼져 있으면 계측 지점의 비용은 원자적 `load` 1회입니다. 켤지는 시작할 때 `TAIDE_PERF`로 한 번 정하고 실행 중에 바꾸지 않습니다.
- 기록은 컴파일 시점에 정해진 슬롯 배열과 `AtomicU64`로 합니다. 공용 잠금을 쓰면 병렬 검색, PTY 리더, Git 작업이 한 잠금에 줄을 서서 계측이 자기 경합을 재게 됩니다. 슬롯을 더하려면 `SpanSlot`·`CounterSlot`의 `ALL`과 `name`을 함께 고칩니다.
- PTY 리더처럼 자주 도는 경로에는 카운터만 둡니다.
- 화면 지연(키 입력에서 그리기까지 등)은 앱의 `native/taide-native-app/src/perf_latency.rs`가 고정 히스토그램으로 따로 기록합니다.

### 2.3 파일 워처의 파일-ID 캐시는 무시 목록으로 좁힌다(`taide_infra::watcher::ScopedIdCache`)

`notify-debouncer-full`은 이름 변경의 두 절반을 잇기 위해 파일-ID 캐시를 둡니다. 기본 캐시는 감시 루트 전체를 훑으며 항목마다 `stat`을 부르고 `IGNORED_DIR_NAMES`를 적용하지 않습니다. TAIDE는 그 자리에 `ScopedIdCache`를 넣어, 이벤트를 남기는 경로와 같은 집합만 색인합니다. 무시하는 폴더는 자신 1개만 넣고 그 아래로 내려가지 않습니다.

- **효과**(이 저장소에서 잰 값, 2026-09-04): 색인 대상 557,474개 → 1,461개, 훑기 3.79초 → 0.01초, 상주 메모리 약 105MB → 0.2MB. 무시 폴더를 새로 만드는 `npm install`이 전체 재색인을 부르던 일도 없어졌습니다.
- **전면 `NoCache`를 쓰지 않는 이유**: macOS FSEvents는 이름 변경 cookie를 주지 않아 파일-ID 비교가 유일한 짝짓기입니다. 캐시를 모두 없애면 앱이 보고하는 경로의 짝짓기까지 잃습니다. 좁힌 캐시는 무시 경계를 넘는 이동에서만 짝짓기를 포기합니다.
- **Git 워처(`WatchScope::GitDir`)는 좁히지 않습니다**: `refs/heads/build/login`의 `build`는 무시할 폴더가 아니라 브랜치 이름입니다.
- **심볼릭 링크**: 링크 자신만 색인하고 그 아래로 내려가지 않습니다.
- 조사 수치와 기각한 안은 `docs/research/2026-09-04-batch4-topics1-5-research.md` 주제 3b에 있습니다.

## 3. 프로젝트 추상화

프로젝트는 폴더와 거기에 붙는 자원의 묶음입니다. 여는 순서와 닫는 순서는 `crates/taide-runtime/src/project_actions.rs`가 정하고, 붙이고 떼는 일은 `ProjectLifecyclePort`를 구현한 앱의 `NativeProjects`(`native/taide-native-app/src/projects.rs`)가 맡습니다.

| 메서드 | 하는 일 |
| --- | --- |
| `detected_kinds` | `Project.capabilities`에 기록할 종류를 정합니다. `.git` 폴더가 있으면 `Git`, 항상 `Terminal` |
| `attach_project_capabilities` | 레이아웃, 파일 워처, Git 워처를 붙입니다(3.1절) |
| `detach_all` | 붙인 자원을 모두 회수합니다(6.3절) |

새 자원을 프로젝트 수명에 묶을 때는 붙이는 코드, `detach_all`, 6.3절 표를 함께 고칩니다.

### 3.1 붙이기는 두 단계다: 만들기(잠금 밖) → 등록(잠금 안)

- 비싼 일(레이아웃 읽기, 워처 시작, IDE lockfile 갱신)은 `project_build::run_project_build`가 `begin_mutation` 밖에서 끝냅니다. 큰 작업 트리를 여는 동안 저장, Git, 레이아웃 변경이 멈추지 않게 하기 위해서입니다.
- 그 뒤 `begin_mutation`을 얻어 프로젝트가 아직 열려 있고 루트가 같은지 다시 확인하고 `AppState`에 등록합니다. 그 사이 닫혔으면 만든 것을 버립니다(워처는 Drop이 중지).
- Git 워처를 등록했으면 `GitStatusChanged`를 한 번 보내, 이벤트로만 갱신되는 화면 캐시를 맞춥니다.
- 프로젝트 열기는 감독된 작업(`native-project-open`)이라 앱을 종료해도 등록이나 되돌리기까지 끝낸 뒤 정리됩니다.

## 4. 화면과 코어 사이의 호출과 이벤트

| 방향 | 통로 | 설명 |
| --- | --- | --- |
| 화면 → 코어, 셸 상태 변경 | `ShellMutation` → `ShellController`(`native/taide-native-ui/src/controller.rs`) | 전용 worker가 `AppState`를 바꾸고 `ShellSnapshot`을 게시합니다 |
| 화면 → 코어, 그 밖의 요청 | `HostCommand` → `HostBridge`(`native/taide-native-app/src/host.rs`) → `HostReply` | worker 하나가 순서대로 처리합니다. 큐 용량은 64입니다. 오래 걸리는 읽기는 worker가 별도 작업으로 떼어 내고 응답만 채널로 받습니다 |
| 화면 → 언어 서버 | `LspBridge`(`native/taide-native-app/src/lsp.rs`) | 자기 worker와 응답 종류를 가집니다 |
| 코어 → 화면 | `AppEvent` → `PaintSink`(`application.rs`) → 영역별 inbox | 어느 스레드에서든 기록만 하고 다시 그리기를 요청합니다. UI 스레드가 다음 프레임에 비웁니다 |

- 한 응답을 기다리느라 프레임을 멈추지 않습니다. 결과는 다음 프레임의 `poll`에서 반영합니다.
- 이벤트에는 파일 내용이나 diff 본문을 싣지 않습니다. 바뀌었다는 사실만 보내고 다시 읽게 합니다.
- 외부에서 들어오는 요청은 세 가지입니다: 두 번째 실행의 인자(`single-instance.rs`), Claude Code IDE 서버(`ide-server.rs`, 127.0.0.1과 lockfile 토큰), 에이전트 hook 서버(`crates/taide-runtime/src/agent_hook_server.rs`).

## 5. 화면 구조(`native/`)

### 5.1 crate

| crate | 책임 | 의존 |
| --- | --- | --- |
| `native/taide-native-app` | 실행 파일. `src/main.rs` → `NativeApplication`(`src/application.rs`). 영역 모듈(`src/domains/*.rs`), host worker, LSP, 터미널 표면, 미리보기, IDE 서버, 메뉴 막대 | 아래 crate 전부와 `crates/taide-*` |
| `native/taide-native-ui` | egui 화면: 셸, 편집기 표면, 탐색기·검색·Git 패널, 설정, 테마·키바인딩·스니펫 편집기, 팔레트, toast·modal·tooltip, 명령 레지스트리, 키맵, 장애 경계 | `taide-native-editor`, `taide-model`. feature `native-host`에서 runtime 계열 |
| `native/taide-native-editor` | egui를 모르는 편집 코어: rope 문서와 뷰, 트랜잭션과 undo, 줄 토큰, 표시 줄 매핑, 접기, 스니펫, JSON·CSS·HTML 언어 서비스, Emmet | `taide-model`, ropey |
| `native/taide-native-syntax` | TextMate 구문 토큰화, 문법 37개, 토큰 테마, 언어 구성, JS 정규식 | `taide-native-editor`, `taide-model` |
| `native/taide-native-terminal` | 터미널 코어, 세션, 입력 인코딩, 선택(`alacritty_terminal` 기반) | `taide-infra`, `taide-model`, `taide-native-retained` |
| `native/taide-native-retained` | 메모리 계측 유틸 | 없음 |
| `native/vendor/*` | 고친 상류 crate 8개. 목록과 변경 내용은 `native/vendor/README.md` | 각자 |

정규식과 구문 엔진은 `taide-native-syntax`에만 둡니다. `taide-native-ui`와 `taide-native-syntax`는 서로 의존하지 않고, 편집기 crate의 자료형(`LineTokens`, 스타일 표, 장식)을 앱이 이어 줍니다.

### 5.2 시작 순서

1. stderr 기록기를 설치합니다. 첫 인자가 `--html-preview-helper`면 HTML 미리보기 helper로 동작하고 끝납니다.
2. 계측을 켤지 정하고 인자를 해석합니다. `--data-dir <절대 경로>`가 없으면 제품 데이터 폴더, 있으면 그 격리 폴더를 씁니다.
3. 같은 데이터 폴더를 쓰는 앱이 이미 떠 있으면 인자를 넘기고 끝납니다.
4. 파일 로그를 열고 runtime과 `TaskSupervisor`를 만든 뒤 `bootstrap::restore`가 상태를 복원합니다.
5. 저장된 창 위치를 적용해 창을 만들고 `NativeApplication`, 메뉴 막대, 단일 인스턴스 중계, 외부 열기 요청을 연결합니다.

| 실행 | 데이터 폴더 | Keychain 서비스 이름 | 로그 |
| --- | --- | --- | --- |
| 제품 | `~/Library/Application Support/net.gumyo.taide` | `net.gumyo.taide` | `~/Library/Logs/net.gumyo.taide/TAIDE.log` |
| `--data-dir` | 지정한 폴더 | `net.gumyo.taide.native-isolated` | `<data-dir>/logs/TAIDE.log` |

제품 데이터 폴더와 Keychain 이름은 v0.3.0까지의 앱과 같으므로 설정과 자격 증명이 그대로 이어집니다.

### 5.3 한 프레임의 흐름

1. `background_tick`: 메뉴, toast 시간, 터미널 입력, 미리보기 무효화를 처리하고 host 응답과 이벤트 inbox를 비웁니다. 구문 토큰, LSP, 설정 변경, 종료 진행도 여기서 다룹니다. 화면을 그리지 않습니다.
2. 키맵: 편집기나 터미널이 키를 소비하기 전에 창 단축키를 가로챕니다. 키맵, 팔레트, 컨텍스트 메뉴는 `src/command-dispatch.rs`의 같은 실행 경로를 씁니다.
3. `NativeShell::show`: 제목줄, 프로젝트 rail, 사이드바, 분할과 탭, 상태바를 그리고 `ShellIntent` 목록을 돌려줍니다.
4. 이번 프레임에 모인 `HostCommand`를 제출하고 intent를 영역별로 처리합니다.
5. overlay: 팔레트, 키바인딩 편집기, 대화상자, tooltip.
6. 보조 창마다 같은 과정을 반복합니다. 보조 창은 eframe의 immediate viewport입니다.
7. `finish_frame`: 편집기 초안 저장, WKWebView 위치 맞추기, toast.

영역(셸, 명령, 편집기, 탐색기·검색, Git, 터미널·에이전트, 설정, 미리보기)마다 `src/domains/<영역>.rs`가 명령, 응답, 상태, 처리 함수를 함께 가집니다.

### 5.4 편집기, 터미널, 미리보기

- **편집기**: `EditorStore`가 문서와 뷰를 소유하고, `NativeEditor`가 입력을 트랜잭션으로 적용하고 그립니다. 앱의 `EditorSyntax`가 편집 내용을 토큰화 worker에 보내고 줄 토큰을 표면에 빌려 줍니다. TypeScript·JavaScript 내장 언어 서비스는 시스템 JavaScriptCore에서 원본 TypeScript 서비스를 실행합니다(`src/editor-typescript.rs`).
- **터미널**: `terminal_host::Hub`가 세션과 프레임 큐를 소유하고 `terminal_surface::Views`가 그립니다. 세션 수, 프레임 바이트, 쓰기 큐에는 상한이 있습니다.
- **미리보기**: 이미지, SVG, PDF, 스프레드시트, 프레젠테이션, HWP는 앱이 디코드해 텍스처로 그립니다. HTML과 비디오·오디오는 WKWebView(`native/vendor/wry-preview`)가 그리고, 파일은 127.0.0.1의 임시 포트에서만 내어 줍니다. WebView는 egui 위에 겹치는 OS 뷰라, overlay가 열려 있는 동안에는 숨깁니다.

### 5.5 장애 경계

앱은 `panic = "unwind"`로 빌드합니다. `main.rs`가 `panic = "abort"` 빌드를 컴파일 오류로 막습니다. `taide_native_ui::error_boundary`가 영역 그리기를 `catch_unwind`로 감싸, 한 영역이 panic해도 그 영역만 오류 화면과 재시도 버튼으로 바뀝니다.

## 6. 수명주기와 자원 회수 규칙

### 6.1 화면 쪽 상태

- 탭, 프로젝트, 창에 묶인 상태는 그 대상이 스냅샷에서 사라질 때 지웁니다. 매 프레임의 reconcile 단계가 살아 있는 대상 목록과 비교합니다.
- 캐시와 inbox에는 상한을 둡니다(예: `provider-events.rs`의 `MAX_PROVIDER_EVENTS`, 문서 256개, 뷰 512개, 터미널 세션 64개).
- 매 프레임 새로 만들 필요가 없는 모양, 글꼴, 텍스처는 revision이나 key가 바뀔 때만 다시 만듭니다.

### 6.2 앱 종료

닫기 요청은 저장하지 않은 문서를 확인한 뒤 초안, 편집기 뷰 상태, 레이아웃을 저장하고 `drain_services`로 정리합니다. `ExitDrain`(`crates/taide-runtime/src/exit_drain.rs`)이 진행 중인 AI 요청, 감독된 작업, 언어 서버 설치와 프로세스, 터미널, 워처 중지를 기다립니다.

### 6.3 프로젝트를 닫을 때 회수하는 자원(정본)

`NativeProjects::detach_all`이 회수하는 전체 목록입니다.

| 자원 | 회수 방법 | 회수하지 않으면 |
| --- | --- | --- |
| 레이아웃 | 저장하지 않은 레이아웃을 먼저 저장(`await_project_flush`)한 뒤 `state.layouts`에서 제거 | 마지막 탭 배치를 잃음 |
| 파일 워처, Git 워처 | 맵에서 제거. Drop이 중지를 예약하고 `WatcherStopTracker`가 끝까지 추적 | 닫힌 프로젝트를 계속 감시 |
| 터미널 세션 | `TerminalStore::kill_project`, `Hub::discard_project` | 셸 프로세스와 스레드가 앱 종료까지 남음 |
| Git 캐시 | `GitStore::remove` | 다시 열 때 옛 저장소 경로와 상태가 보임 |
| 트리 캐시 | `TreeStore::remove` | 다시 열 때 옛 폴더 목록이 보임 |
| IDE lockfile | 남은 프로젝트로 다시 씀 | Claude Code가 닫힌 폴더를 작업 폴더로 봄 |

Git 상태 캐시는 프로젝트마다 마지막 결과 하나를 가지고 있고, 파일 변경과 Git 이벤트가 오면 무효화합니다. 워처가 놓친 변경에 대비한 상한은 2초(`STATUS_CACHE_TTL`)이고, 계산하는 동안 무효화가 들어오면 그 결과를 저장하지 않습니다.

## 7. 플랫폼 분기 격리

- 제품은 macOS 전용입니다. 제품 데이터 경로도 macOS에서만 정의돼 있습니다.
- 공용 crate의 OS 분기(`cfg`)는 자원을 다루는 코드에만 둡니다. PTY, 자식 프로세스, 파일 권한, 휴지통, 언어 서버 도구가 여기에 듭니다.
- AppKit, WKWebView, CoreText, CoreGraphics를 부르는 코드는 앱 crate의 macOS 전용 모듈(`app-menu-bar.rs`, `preview_macos.rs`, `preview_pdf_macos.rs`, `system_fonts.rs` 등)에 둡니다.

## 8. 프로세스 구성

- 앱 프로세스 1개. 창이 여러 개여도 프로세스는 하나입니다.
- 자식 프로세스: 터미널 셸, 언어 서버, HTML 미리보기 helper(같은 실행 파일을 `--html-preview-helper`로 실행).
- `taide` 명령: 앱 실행 파일을 파일 경로와 함께 실행합니다. 앱이 이미 떠 있으면 단일 인스턴스 중계가 그 앱에 요청을 넘깁니다. `--wait`는 그 탭이 닫힐 때까지 기다립니다(`docs/features/agent-integration.md`).
