# 데이터 모델 · 영속화 (세션 복원)

> 무엇이 어디에 저장되고, 앱을 다시 켤 때 무엇이 복원되는지의 정본. 2026-12-22 에 Rust-native 앱 기준으로 고쳤다.
> 저장 형식은 v0.3.0 까지의 Tauri 앱과 같다. 두 앱이 같은 데이터 폴더를 쓴다.
> 상태 소유권 원칙은 ADR-0004, 저장 방식 결정은 ADR-0009.

## 1. 상태의 세 층위

| 층위 | 보관 위치 | 수명 | 예 |
|------|----------|------|-----|
| 영속 상태 | 디스크 (앱 데이터 디렉토리) | 앱 재시작 후에도 유지 | 프로젝트 목록, 탭·스플릿 레이아웃, 설정, 테마, 미저장 버퍼 |
| 런타임 상태 | Rust AppState (메모리) | 앱 실행 중 | pty 세션·스크롤백, git status 캐시, LSP 세션, watcher |
| 표시 상태 | 앱의 화면 상태(메모리) | 그 탭·창이 있는 동안 | 호버, 드래그 중, 포커스, 입력 중 텍스트 |

- **앱 재시작**: 영속 상태만 복원. 터미널은 세션(탭·cwd·셸)만 복원되고 스크롤백 내용은 새로 시작
  (스크롤백 디스크 저장은 하지 않는다 — 용량·민감정보 노출 대비 이득 없음).

## 2. 디스크 레이아웃

앱 데이터 디렉토리(`~/Library/Application Support/net.gumyo.taide/`, `--data-dir` 를 주면 그 폴더) 기준:

```
net.gumyo.taide/
├── settings.json            앱 전역 설정 (테마 선택, 폰트, 셸 오버라이드, 키바인딩 오버라이드,
│                            LSP: organizeImportsOnSave·fixAllOnSave(기본 false)·
│                            editorCodeLensEnabled(기본 true) — Wave A, `features/lsp.md` §3.
│                            editorSemanticHighlighting(기본 true)·editorFormatOnType(기본 false)·
│                            editorFormatOnPaste(기본 false)·emmetEnabled(기본 true) — Wave F,
│                            `features/editor.md` §8/§9/§11.
│                            aiAutoTabEnabled(기본 false)·aiProvider·aiModel·aiOmlxBaseUrl — Wave G,
│                            `features/ai.md` §1, 필드 리네임은 §7. aiOmlxBaseUrl(sync 업로드
│                            대상에서 제외 — d-41,
│                            `acknowledge/2026-08-25-d41-omlx-baseurl-strip-contract.md`).
│                            remoteAllowedHosts(기본 []) — Wave B,
│                            `acknowledge/2026-08-15-wave-b-hardening-contract.md`. 원격 접속용
│                            설정이라 지금 앱은 쓰지 않고 값만 보존한다. 이전 앱의 규칙은
│                            항목에 `*.` 접두 와일드카드 허용 — 손 QA 1차 수정(2026-08-18),
│                            `acknowledge/2026-08-18-hand-qa-fix-contract.md` §2.3(선두 1레이블만
│                            매칭, 베이스 도메인 자신은 불포함 — RFC 6125).
│                            themeId 를 `settings_set_theme` 로 바꾸면 followSystemTheme 이 자동으로
│                            false 로 꺼진다 — 손 QA 1차 수정(2026-08-18), 이전엔 이 플래그가 켜진
│                            채로 테마를 골라도 `theme_get_current` 가 계속 OS 테마로 재해석해 선택이
│                            조용히 무시됐다.
│                            recentSearches(기본 [], 상한 20·중복 제거는 검색 패널이 하고 저장은
│                            받은 그대로) — Wave D,
│                            `acknowledge/2026-08-15-wave-d-search-nav-contract.md` §3.5.
│                            zenFullscreen(기본 false)·zenHideStatusBar(기본 true) — Wave I, §8.
│                            editorBracketPairGuides·editorSmoothScrolling·
│                            editorCursorSmoothCaretAnimation·editorSuggestPreview(전부 기본
│                            false)·editorRulers(기본 [] — 1~1000 범위·중복 제거·오름차순·16개
│                            상한으로 정규화)·editorDiffHideUnchangedRegions·editorDiffShowMoves
│                            (기본 false) — d-53 U1, `features/editor.md` §15·`features/git.md` §4.
│                            trimTrailingWhitespaceOnSave·insertFinalNewlineOnSave(전부 기본
│                            false — 저장 파이프라인 공통 정리, 포맷 이후 적용) — d-53 U2,
│                            `features/editor.md` §16.
│                            editorConfigEnabled(기본 false — 파일 열기 시 그 파일의 .editorconfig
│                            체인을 해석해 들여쓰기·on-save 정리를 개인 설정보다 우선 적용) —
│                            d-53 U3, `features/editor.md` §17)
├── prompts/                 사용자 AI 프롬프트 오버라이드(`<id>.json`, `auto-tab-default`·
│                            `inline-edit-default`·`commit-message-default`) — Wave G,
│                            `features/ai.md` §5
├── session.json             전역 세션 — 열린 프로젝트 목록·순서, 활성 프로젝트(= 포커스 셸 슬롯의
│                            프로젝트), shellSlots(셸 슬롯 분할 트리)·focusedShellSlot·
│                            windowChrome(zen·사이드바 레일 접힘) — 전부 `#[serde(default)]`,
│                            d-62, §22. groups(사이드바 프로젝트 그룹 — 이름·색·멤버·접힘,
│                            `#[serde(default)]` — d-62 2c, §23).
│                            창 크기/위치는 native-window-state.json
├── native-window-state.json 메인 창의 크기·위치 (`native/taide-native-app/src/window-state.rs`)
├── projects/
│   └── {projectId}/
│       ├── project.json     루트 경로, 이름, 부착 capability 설정 (프로젝트별 오버라이드 포함),
│                            lastOpenedAt(밀리초 epoch, `#[serde(default)]` — d-27, §18),
│                            display(사이드바 아이콘·라벨·색 오버라이드, `#[serde(default)]` — §20)
│       ├── layout.json      탭·스플릿 트리, 탭 순서, 활성 탭, 에디터별 viewState(커서·스크롤)
│       └── buffers/         미저장(dirty) 버퍼 미러 — 파일 경로 해시별 스냅샷
├── themes/                  사용자 커스텀 테마 (*.json) — theme-system.md 스키마
├── snippets/                사용자 스니펫 (`<languageId>.json` + `*.code-snippets`, VS Code 호환
│                            포맷) — Wave F, `features/editor.md` §10
├── plugins/                 설치된 플러그인 (features/plugins.md)
├── locales/                 사용자 언어팩 (*.json — `crates/taide-locale`·`taide-sync` 가 읽고 씀)
└── lsp/                     다운로드된 LSP 서버 바이너리 (`lsp/<serverId>/<version>/` — paths.rs lsp_dir 계열)
```

> 앱 로그는 이 트리 밖의 `~/Library/Logs/net.gumyo.taide/TAIDE.log` 에 쓰인다. `--data-dir` 로 켜면
> 그 폴더의 `logs/TAIDE.log` 다. 개발과 검사는 `--data-dir` 로 격리한다(`docs/debugging.md` 1·2절).

## 3. 핵심 타입 (정본은 `crates/taide-model/src/`)

```rust
struct SessionState {
    version: u32,                       // 스키마 버전 — 마이그레이션 기준
    projects: Vec<ProjectRef>,          // 순서 = 사이드바 표시 순서
    active_project: Option<ProjectId>,  // d-62: 의미 재정의 = "포커스 셸 슬롯의 프로젝트"
    shell_slots: Option<ShellSlotTree>, // d-62 신설 — 메인 창의 프로젝트 셸 분할 트리, §22
    focused_shell_slot: Option<ShellSlotId>,  // d-62 신설 — §22
    window_chrome: WindowChrome,        // d-62 신설 — 창 단위 zen·사이드바 레일 접힘, §22
    groups: Vec<ProjectGroup>,          // d-62 2c 신설 — 사이드바 프로젝트 그룹, 순서 = 표시 순서, §23
}
// 창 크기·위치는 native-window-state.json 이 담당

enum ShellSlotTree {                    // d-62 — PaneNode 와 같은 모양, 리프 페이로드만 다르다(프로젝트)
    Split { dir: SplitDir, children: Vec<ShellSlotTree>, sizes: Vec<f32> },  // 항상 2-ary
    Leaf  { slot_id: ShellSlotId, project_id: ProjectId },
}

struct WindowChrome { zen: bool, sidebar_rail_collapsed: bool }   // d-62 — §22

struct ProjectGroup {                   // d-62 2c — 사이드바 조직화. 열림 여부는 session.projects 가 정본, §23
    id: ProjectGroupId,                 // group-<uuid>
    name: String,                       // 제어문자 제거 + 트림 후 1~40 코드포인트
    color: Option<String>,              // ProjectDisplay 와 같은 graph.lane1..lane12 팔레트
    members: Vec<ProjectId>,            // 소속 집합 — 한 프로젝트는 한 그룹에만 속한다
    collapsed: bool,                    // 사이드바에서 멤버를 접어 뒀는지
}

struct ProjectRef { id: ProjectId, root: PathBuf, name: String, display: ProjectDisplay }
// display 는 Project.display 의 미러 — upsert_project_ref 가 root/name 과 같은 지점에서 동기화 (§20)

struct ProjectDisplay {                 // 사이드바 표시 오버라이드 — 전부 Option, 기본 폴더 아이콘
    icon: Option<String>,               // 큐레이션 lucide 아이콘 이름 ([a-z0-9-], ≤64바이트)
    label: Option<String>,              // 1~4 코드포인트 짧은 텍스트 라벨
    color: Option<String>,              // graph.lane1..lane12 색 토큰 이름
}

struct ProjectLayout {
    version: u32,                       // Wave I: 2 (§8 마이그레이션 참조)
    root: PaneNode,                     // 스플릿 트리 — main 창
    focused_pane: PaneId,
    revision: u32,                      // 낙관적 동시성 카운터 — LayoutChanged{projectId, revision} 로 브로드캐스트
    closed_tabs: Vec<ClosedTab>,        // 최근 닫은 탭 스택(≤ CLOSED_TAB_STACK_LIMIT=20) — 재-오픈 지원
    auxiliary_windows: Vec<AuxWindowLayout>,  // Wave I 신설 — §8
    shell_view: ShellViewState,               // Wave I 신설 — §8
}

enum PaneNode {
    Split { id: PaneId, dir: SplitDir, children: Vec<PaneNode>, sizes: Vec<f32> },
    Leaf  { id: PaneId, tabs: Vec<Tab>, active: Option<TabId> },
}

struct Tab {
    id: TabId,
    kind: TabKind,                      // File{path} | Terminal{sessionId, cwd?} | Settings
                                         // | Diff{path,staged,compareWith?,rev?,parentRev?,beforePath?}
                                         //   (rev? 이하 3필드는 손 QA 1차 수정(2026-08-18) 신설 —
                                         //   커밋 diff 확장, 전부 #[serde(default)] 로 하위 호환)
                                         // | ClaudeDiff{requestId,path} | Welcome | Untitled{index} | SearchEditor{query}(Wave D)
                                         // | AppFile{target}(Wave I) — 9종, §8
    title: String,
    pinned: bool,
    preview: bool,
    dirty: bool,
    view_state: Option<String>,         // 에디터별 커서·스크롤·접기 — Monaco view state 와 같은 모양의 JSON 문자열(이전 앱과 호환)
}

struct ClosedTab { tab: Tab, pane_id: PaneId, index: u32 }
```

- `ProjectId` 는 **UUID** 다. 경로 해시가 아니므로 폴더가 이동해도 프로젝트 상태를 잇는다
  (재시작 시 root 부재이면 사용자에게 재연결/제거 선택 제공).
- `TabKind` 는 확장 가능한 enum — 새 탭 타입이 여기 추가된다.
- 탭 복원 규칙: File 탭은 경로 존재 확인 후 복원(부재 시 탭 제거·알림), Terminal 탭은
  같은 cwd·셸로 새 pty 를 시작해 복원.

## 4. 쓰기 전략

- **쓰는 주체는 공용 코어뿐이다** (화면 코드는 데이터 폴더에 직접 쓰지 않는다 — ADR-0004).
- 변경 시 debounce(수 초) 저장 + 앱 종료 시 flush. 크래시 대비로 debounce 저장이 사실상의 스냅샷.
- **원자적 쓰기**: 임시 파일 작성 → fsync → rename. 부분 쓰기로 인한 세션 파괴 방지.
- 로드 실패(파손·버전 불일치) 시: 백업(`*.bak`) 시도 → 실패 시 해당 파일만 기본값으로 재생성하고
  사용자에게 알림. 전체 세션을 침묵 초기화하지 않는다.

## 5. 스키마 버전·마이그레이션

- 모든 영속 파일은 `version` 필드를 가진다. 로더는 `현재 버전`까지 순차 마이그레이션 함수를 적용한다.
- 필드 추가는 `#[serde(default)]` 로 무마이그레이션 흡수, 구조 변경만 버전을 올린다.

## 6. 미저장 버퍼 미러 (dirty mirror, Hot Exit — 기능 확장 3차)

> 계약: `docs/acknowledge/2026-08-14-hotexit-remote-password-contract.md` §3.1.
> 구현: `crates/taide-file/src/service.rs`(스키마·판정) · `native/taide-native-app/src/persistence.rs`(언제 쓸지) ·
> `native/taide-native-app/src/mirror-sweep.rs`(정리).

### 6.1 경로 미러 — `buffers/<pathHash>.json`

파일이 있는 탭의 dirty 내용은 debounce 로 경로 해시(FNV-1a 64bit hex) 파일명으로 스냅샷된다.

```rust
struct MirrorFile {
    path: String,
    content: String,
    saved_at_ms: f64,
    #[serde(default)]
    disk_modified_ms: Option<f64>,  // 미러를 쓸 때 디스크에서 읽은 원본의 mtime
}
```

- `list_mirrors` 는 저장된 `MirrorFile` 각각에 대해 **현재** 디스크 mtime 을 다시 읽어
  `disk_modified_ms`(baseline) 와 비교한 뒤 `MirrorEntry { path, content, savedAtMs, diskModifiedMs, conflict }`
  로 반환한다. `conflict = 현재_mtime > baseline`(baseline 이 `None` 이면 항상 `false`).
- 미러의 원본 파일이 디스크에서 사라졌으면 **그 항목은 목록에서 제외한다**(유령 복원 금지). 미러
  JSON 자체는 지우지 않고 `prune_mirrors` 의 정리 대상으로 남긴다.
- `clear_mirror` 는 하나를 지운다(저장에 성공했을 때, "디스크 내용 사용" 을 골랐을 때).
  `prune_mirrors` 는 `keep_paths` 에 없는 미러(닫힌 탭·삭제된 파일 등)를 한꺼번에 지운다(프로젝트를 열 때).

### 6.2 untitled 미러 — `buffers/untitled/<tabId>.json`

경로가 없는 untitled 탭은 별도 축으로 `TabId` 를 키로 미러된다(`ensure_within_root` 비대상).

```rust
struct UntitledMirrorFile {
    tab_id: String,
    content: String,
    saved_at_ms: f64,
}
```

- Untitled 탭 자체도 **레이아웃에 영속**된다(`crates/taide-layout/src/service.rs`). 다시 켜면 탭이 먼저
  복원되고, 그 탭이 활성화될 때 이 미러에서 내용을 읽는다.

### 6.3 종료 시 0-손실 플러시

창을 닫거나 앱을 끝내면 저장하지 않은 문서를 확인한 뒤, 남은 초안을 모두 미러로 쓰고 편집기 뷰 상태와
레이아웃을 저장한 다음에 자원을 정리한다. 쓰기가 실패하면 종료를 멈추고 앱을 계속 쓸 수 있게 되돌린다.
종료 순서는 `docs/architecture.md` 6.2절이다.

### 6.4 판정 기준 요약

| 판정 | 근거 |
|------|------|
| 복원 가능 | 미러 존재 + 원본 파일이 현재 디스크에 존재 |
| conflict | `현재 디스크 mtime > 미러의 disk_modified_ms baseline` |
| 목록에서 제외 | 원본 파일이 디스크에서 사라짐(경로 미러) — 유령 복원 금지 |
| 정리(prune) | 열린 탭(`keep_paths`) 에 없는 경로 미러 — 프로젝트 열 때 |
| 미러 삭제(clear) | 저장 성공(자동) · "디스크 내용 사용" 선택 · 탭 닫기 |

## 7. 설정 필드 리네임 — `ai_auto_tab_provider`/`ai_auto_tab_model` → `ai_provider`/`ai_model` (Wave G)

> 계약: `docs/acknowledge/2026-08-16-wave-g-ai-contract.md` §3.1. 상세: `features/ai.md` §1.

- 자동완성 전용이던 `Settings.ai_auto_tab_provider`/`ai_auto_tab_model` 이 Inline Edit·AI 커밋
  메시지까지 공유하는 필드로 일반화되며 `ai_provider`/`ai_model` 로 리네임됐다(저장되는 키는
  `aiAutoTabProvider`/`aiAutoTabModel` → `aiProvider`/`aiModel`). `ai_auto_tab_enabled` 는
  auto-tab 전용 토글이라 이름 그대로 유지한다.
- **하위호환 메커니즘 — `#[serde(alias = ...)]` 가 아니다.** 필드 alias 대신, 타입으로 읽기 전에 JSON 객체의
  `aiAutoTabProvider`/`aiAutoTabModel` 키를 `aiProvider`/`aiModel` 로 옮긴다
  (`crates/taide-settings/src/service.rs` 의 `migrate_legacy_ai_provider_keys`). 새 키가 이미 있으면 옛 키는
  건드리지 않고, `Settings`/`SettingsPatch` 에 없는 필드라 읽을 때 무시된다. 그래서 두 타입은 옛 필드명을 모른다.
- **적용 지점은 디스크와 동기화 페이로드를 읽는 두 곳뿐이다** — `load_settings`(→ `read_settings_file`) 와
  `crates/taide-sync/src/service.rs` 의 `parse_synced_payload`(gist 다운로드). 앱 안에서 만드는
  `SettingsPatch` 는 처음부터 새 필드명을 쓰므로 적용하지 않는다.
- 검증: `migrate_legacy_ai_provider_keys` 자체의 역직렬화 테스트(`crates/taide-settings/src/service.rs`) +
  구 필드명으로 저장된 `settings.json` 을 읽는 통합 테스트 + gist 페이로드 쪽 동일 테스트
  (`crates/taide-sync/src/service.rs`). 필드 단위 alias 대비 이 방식의 트레이드오프: 마이그레이션 지점이 "역직렬화가
  일어나는 모든 곳"이 아니라 "JSON 을 처음 읽어들이는 두 진입점"으로 좁혀지므로, 향후 구 페이로드를
  읽는 새 진입점이 추가되면 이 사전 마이그레이션 호출을 함께 추가해야 한다(자동으로 따라오지 않음).

## 8. 레이아웃 스키마 v2 — 멀티 윈도우·Zen·AppFile (Wave I)

> 계약: `docs/acknowledge/2026-08-16-wave-i-shell-workspace-contract.md` §3.1/§3.2/§3.3.
> 상세: `layout-shell.md` §7, `window-chrome.md` §5, `tabs.md` §3.1/§4.4.

- **`LAYOUT_SCHEMA_VERSION` 1 → 2.** 순수 가산(additive) 변경 — v1 이 갖던 필드는 그대로이고
  `auxiliary_windows`/`shell_view` 두 필드만 새로 붙는다. 둘 다 `#[serde(default)]` 라 v1 JSON 은
  구조 변경 없이 현재 `ProjectLayout` 형태로 그대로 역직렬화된다.
- **마이그레이션은 이번에 처음 생겼다.** Wave I 이전에는 `load_layout` 이 `version` 이 현재와 다르면
  무조건 `default_layout()` 로 폴백해 **기존 탭을 전량 유실**시켰다(§2 확정 사실 5). 이제는
  `version <= LAYOUT_SCHEMA_VERSION` 이면 `migrate_layout` 이 버전 필드만 올려 스탬프하고 탭은 그대로
  보존한다. `default_layout()` 폴백은 ① JSON 자체가 파싱 불가(파손)이거나 ② 이 빌드가 모르는 **더
  높은** 버전일 때만 남는다(다운그레이드 마이그레이션은 안전하게 만들 수 없으므로). 회귀 테스트가
  실제 v1 형태 JSON(신필드 제거 후 저장)의 왕복을 고정한다(`crates/taide-layout/src/service.rs`
  `v1_레이아웃_파일은_기존_탭을_보존한채_v2로_마이그레이션된다`).
- **`AuxWindowLayout`** — 보조 편집 창(`editor-<n>`) 하나당 하나, main 창과 **구조적으로 동일한**
  자기만의 스플릿 트리를 가진다.

  ```rust
  struct AuxWindowLayout {
      slot: u32,             // 창의 논리적 식별자 — OS 창 라벨(editor-<n>)과 1:1 이 아니다.
                              // 라벨은 Rust 가 재사용 가능한 최소 미사용 번호로 발급하고, slot 은
                              // 레이아웃이 "이 트리는 어느 보조 창의 것인가"를 기억하는 값이다.
      root: PaneNode,
      focused_pane: PaneId,
  }
  ```

  - 보조 창을 닫으면(플레인 ✕/⌘W 로 마지막 탭까지 다 닫아 빈 트리가 된 경우는 예외 — 아래 참조)
    Rust 가 그 슬롯의 탭 전체를 main 창 포커스 pane 말미로 옮기고 슬롯 자체를 제거한다
    (`crates/taide-layout/src/service.rs` 의 `return_auxiliary_window_tabs`) — VS Code 는 보조 창을 닫으면 탭이
    그냥 사라지지만, TAIDE 는 "0-손실" 철학상 항상 main 으로 복귀시킨다.
  - `layout_move_tab_to_window` 로 빈 슬롯이 만들어지면 그 자리에서 즉시 슬롯이 제거된다
    (`cleanup_emptied_auxiliary_windows`). 사용자가 보조 창 안에서 그냥 마지막 탭을 닫아 트리가
    비는 경로는 이 정리를 타지 않는다 — 앱(`native/taide-native-app/src/auxiliary-windows.rs`)이 빈 창을
    닫는다(재시작 시 빈 슬롯은 저장 단계에서 제외되어 복원되지 않는다).
  - 재시작 시 열려 있던(활성 프로젝트 여부와 무관하게, 세션에 남아있는 모든 프로젝트의) 보조 창을
    앱이 레이아웃에서 읽어 모두 다시 띄운다.
- **`ShellViewState`** — main 창 전용 표시 상태(보조 창은 사이드바·상태바가 원래 없는 에디터 전용
  크롬이라 이 값의 영향을 받지 않는다).

  ```rust
  struct ShellViewState {
      zen: bool,               // 기본 false
      sidebar_collapsed: bool, // 기본 false — 사이드바 폭은 여기에 없다
  }
  ```

  - Zen 모드는 사이드바·탭바·(설정에 따라) 상태바를 숨긴다. `Settings.zen_fullscreen`(기본 false)이
    켜져 있으면 Zen 진입 시 OS 창도 함께 전체화면 전환한다.
    `Settings.zen_hide_status_bar`(기본 true)가 상태바까지 숨길지를 결정한다.
- **`TabKind::AppFile`** — 프로젝트 폴더 밖에 있는 앱 소유 파일(`settings.json`, 프롬프트 템플릿
  오버라이드)을 일반 파일 탭과 같은 UX(탭·dirty 표시·닫기 확인)로 열되, 그 파일들이 실제로 어느
  경로에 있는지는 레이아웃에 적지 않는다.

  ```rust
  enum AppFileTarget {
      Settings,
      Prompt { id: PromptTemplateId },  // 'auto-tab-default' | 'inline-edit-default' | 'commit-message-default'
  }
  ```

  - 읽기/쓰기는 전용 경로(`crates/taide-app/src/service.rs`)로만 하며 `root_guard` 의 프로젝트
    루트 검증 대상이 아니다(경로는 `AppPaths` 안에서만 만든다).
  - **hot-exit 미러는 1차 제외**(계약 명시) — 저장하지 않은 `AppFile` 탭 내용은 창이 비정상 종료되면
    복구되지 않는다.
  - **"닫기 시 확인" 은 `AppFile` 에 적용되지 않는다(2026-09-17 정정)**. 이 줄과 Wave I 계약이 전제한 "기존
    파일 탭의 dirty 닫기 흐름을 그대로 재사용한다" 는 당시 **그 흐름 자체가 없었다**는 점에서 사실이 아니었다 —
    `tabs.md` §8 이 요구하던 저장/버리기/취소 다이얼로그는 d-67 에 와서야 구현됐고(`tabs.md` §8.1), 그 게이트
    대상은 `TabKind::File` 과 `Untitled` 의 dirty 탭**뿐**이다. `AppFile` 탭은 종전대로 확인 없이 닫힌다. dirty
    표시(탭 바 점) 자체는 다른 탭과 같은 경로를 쓴다. 미러가 없어 닫기가 지울 초안도 없다는
    점이 `File` 탭과 다르고, 확장한다면 미러 도입과 함께 판단할 문제다.
  - 동일 `target` 을 여러 pane 에 중복해서 여는 정책은 일반 파일 탭과 동일(같은 leaf 안에서는 재사용,
    다른 leaf 로는 명시적 분할 이동으로만 중복 — `tabs.md` §3).
- **`Settings` 신규 필드 2종**: `zen_fullscreen: bool`(기본 false) · `zen_hide_status_bar: bool`
  (기본 true). 둘 다 `SettingsPatch`/sync 페이로드에 포함된다.

## 9. Wave A~I 신규 도메인 타입 — 영속 스키마에 포함되는 것

> 정본은 `crates/taide-model/src/` 의 `snippet.rs`·`app.rs`·`search.rs` 다. 아래 세 타입은 §1의 "영속 상태"에
> 실제로 쓰인다.

### 9.1 스니펫 파일 — `snippets/<languageId>.json` · `*.code-snippets` (Wave F)

```rust
enum SnippetStringOrList { Single(String), Multiple(Vec<String>) }  // #[serde(untagged)] — 문자열 하나 또는 문자열 배열

struct SnippetEntry {
    prefix: SnippetStringOrList,
    body: SnippetStringOrList,
    description: Option<SnippetStringOrList>,  // 없으면 직렬화 생략
    scope: Option<String>,                     // `.code-snippets` 전용(languageId 콤마 목록), 완성 후보를 만들 때 해석
}

struct SnippetFile { file_name: String, snippets: BTreeMap<String, SnippetEntry> }
```

- VS Code 스니펫 스키마 호환. `isFileTemplate`/`include`/`exclude` 는 의도적으로 모델링하지 않는다
  (알 수 없는 JSON 필드는 serde 기본 동작으로 조용히 버려짐 — `2026-08-15-wave-f-editor-presentation-contract.md`
  §3.3 "1차 무시" 결정).
- 파싱 실패 파일은 목록에서 스킵 + 로그만 남긴다(테마 목록 로딩과 동일한 견고성 원칙). 코어는
  캐시하지 않고, 앱이 저장이나 삭제에 성공하면 목록을 다시 읽는다.

### 9.2 AI 프롬프트 오버라이드 — `prompts/<id>.json` (Wave G)

```rust
struct AiPromptTemplate            { version: u32, fim: AiFimPromptTemplate, chat: AiChatPromptTemplate }  // 기존(auto-tab)
struct AiInlineEditPromptTemplate  { version: u32, system: String, user: String }  // Wave G 신설
struct AiCommitMessagePromptTemplate { version: u32, system: String, user: String }  // Wave G 신설
```

- `id` 는 `app::types::PromptTemplateId`(`auto-tab-default` | `inline-edit-default` |
  `commit-message-default`, kebab-case 직렬화)와 1:1. `ai::prompt::load_*` 가 `prompts_dir()/{id}.json`
  을 읽어 실패(부재·파싱 실패) 시 내장 기본값(`bundled_*_template`)으로 폴백한다.
- Inline Edit·AI 커밋 메시지가 별도 템플릿 파일로 분리된 이유: 기존 `AiPromptTemplate`(auto-tab, FIM
  구조)과 셰이프가 달라 재사용하면 사용자 오버라이드가 서로 충돌한다 —
  `2026-08-16-wave-g-ai-contract.md` §2-3.
- `TabKind::AppFile { target: AppFileTarget::Prompt { id } }` 로 이 파일들을 일반 파일 탭처럼 여닫을
  수 있다(§8). hot-exit 미러 대상에서는 제외.

### 9.3 `SearchQuery` — `TabKind::SearchEditor` 에 임베드되어 `layout.json` 에 영속 (Wave D)

```rust
struct SearchQuery {
    text: String,
    case_sensitive: bool,           // 기본 false
    whole_word: bool,                // 기본 false
    regex: bool,                     // 기본 false
    include_glob: Option<String>,
    exclude_glob: Option<String>,
    context_lines: u32,              // 기본 0 — Search Editor 만 opt-in, 기존 퀵서치 패널은 컨텍스트 없음 그대로
    respect_gitignore: bool,         // 기본 true — VS Code `search.useIgnoreFiles` 기본값과 동일
}
```

- Search Editor 탭은 **쿼리만** 영속하고 결과(`SearchMatch[]`)는 영속하지 않는다 — 재시작 시
  탭 복원 직후 `search_run` 을 다시 실행한다(대량 결과를 매 세션 저장 파일에 태우지 않기 위함,
  `2026-08-15-wave-d-search-nav-contract.md` §3.4). `SearchMatch` 자체는 §10.3 참조.
- `context_lines`/`respect_gitignore` 모두 `#[serde(default = ...)]` 라 이 필드가 없던 이전 호출부
  (퀵서치 패널)도 그대로 역직렬화된다.

## 10. 저장하지 않는 타입

태스크, Git 응답, 검색 결과, AI 요청처럼 디스크에 쓰지 않는 자료형은 `crates/taide-model/src/` 의 해당 파일이 정본이다. 2026-12-22 까지 여기 있던 목록은 `docs/history/2026-12-22-data-model-ipc-types.md` 로 옮겼다.

## 11. 설정 변경 알림 — `AppEvent::SettingsChanged`

- 설정 화면의 patch, gist 내려받기, `settings.json` 직접 편집(§8 의 `AppFile`)은 모두
  `crates/taide-runtime/src/settings_actions.rs` 의 `apply_and_broadcast` 를 거쳐 저장하고 이 이벤트를 한 번 보낸다.
- 화면은 이벤트를 받아 테마·글꼴·편집기·터미널 표시를 다시 만든다(`native/taide-native-app/src/presentation-refresh.rs`).

## 12. 손 QA 1차 발견 6건 수정 — 영속 스키마 영향 (2026-08-18)

> 계약: `docs/acknowledge/2026-08-18-hand-qa-fix-contract.md`. 당시의 이벤트/커맨드 목록은
> `docs/history/2026-12-22-ipc-contract-tauri.md`(§3 "손 QA 1차 발견 6건 수정") — 이 절은 §2/§3 의 영속 스키마가 실제로 어떻게
> 바뀌었는지에 한정한다.

- **`TabKind::Diff` 확장**(§3): `rev`/`parentRev`/`beforePath` 옵션 필드 3종 — `rev` 가 있으면 그
  탭은 워킹트리/스테이지 diff 가 아니라 특정 커밋의 파일 diff 를 뜻한다. 전부
  `#[serde(default)]` 라 구 `layout.json`(이 필드 세트가 생기기 전에 저장된 파일)도 그대로
  역직렬화된다 — `compare_with` 가 이미 쓰던 것과 같은 하위 호환 패턴. `ProjectLayout.version` 은
  그대로 2 다(스키마 버전을 올릴 필요가 없는 순수 옵션 필드 추가).
- **`settings.json` — `remoteAllowedHosts` 항목 형태 확장**(§2): 항목 문자열에 `*.` 접두를 허용하는
  것만 바뀌었고, 필드 자체의 타입(`Vec<String>`)·저장 위치는 그대로다. 저장되는 값은 sanitize 를
  통과한 소문자 문자열이므로(대소문자 무시 매칭), 예전에 저장된 비-와일드카드 항목과 섞여 있어도
  파싱/마이그레이션이 필요 없다.
- **`settings.json` — `themeId` 변경 시 `followSystemTheme` 자동 false**(§2): 저장 포맷 변경은
  없다(두 필드 모두 기존 필드). 기존에 저장된 `{ themeId, followSystemTheme: true }` 조합은 다음에 테마를
  고를 때까지 그대로 유지된다(마이그레이션 없음, 읽기 시점 강제 정정 없음).

## 13. T0 감사 데이터·기능 수정 — 영속 스키마·타입 영향 (2026-08-18)

> 계약: `docs/acknowledge/2026-08-18-audit-t0-fix-contract.md` §2.2~§2.4. 이벤트/커맨드 전체
> 카탈로그는 `docs/history/2026-12-22-ipc-contract-tauri.md`(§3 "T0 감사 데이터·기능 수정") — 이 절은 §2/§3/§9/§10 의
> 영속 스키마·타입이 실제로 어떻게 바뀌었는지에 한정한다.

- **`SettingsPatch` — 클리어 가능 문자열 6필드에 3상태 규약 일반화**(#22, 사용자 결정 7): §7 이 이미
  `aiProvider`/`aiModel` 리네임을 다뤘던 그 두 필드에 더해 `shellOverride`·`editorFontFamily`·
  `terminalFontFamily`·`uiFontFamily` 까지 총 6필드가, `aiOmlxBaseUrl`(기능 확장 1차부터 있던
  선례)과 같은 **"필드 생략=건드리지 않음, `Some(\"\")`=`None` 으로 해제, 그 외=설정"** 규약을
  따른다. `Settings`/`SettingsPatch` 의 필드 타입 자체는 그대로 `Option<String>` 이다 — 온전히 `apply_patch` 의 병합
  로직(`merge_clearable_string`) 쪽 의미 변경이다. 디스크(`settings.json`)에 저장되는
  `Settings` 자체의 형태는 바뀌지 않는다(값이 있으면 `Some(value)`, 없으면 필드 자체가 `null` —
  patch 의 "생략" 규약과 무관). 구 클라이언트(이 규약을 모르는)가 만든 `SettingsPatch` 는 클리어가
  필요한 필드를 계속 `null` 로 보내 "건드리지 않음"으로 해석되므로 하위호환은 유지되지만, 그
  클라이언트에서는 해당 필드를 시스템 기본값으로 되돌리는 조작 자체가 여전히 불가능하다(신 UI 로
  전환해야 해소).
- 이 배치의 Git·검색·LSP 응답 타입 변경은 디스크에 쓰지 않는 타입이라
  `docs/history/2026-12-22-ipc-contract-tauri.md` 의 기록과 `crates/taide-model/src/` 를 본다.

## 14. 설정 값의 보정

> 계약: `docs/acknowledge/2026-08-18-audit-t1-batch1-contract.md` §1.

- `editorRenderWhitespace`·`editorCursorStyle`·`editorCursorBlinking`·`terminalCursorStyle` 은 정해진 값만 가지는 열거형이고(`crates/taide-model/src/settings.rs`) 기본값이 있다. `aiProvider` 는 `AiProviderId` 이고 기본값이 없다.
- 손으로 고친 파일이나 다른 빌드가 쓴 gist 에 허용되지 않은 값이 있으면, 타입으로 읽기 전에 `sanitize_legacy_settings_values`(`crates/taide-settings/src/service.rs`)가 기본값(`aiProvider` 는 `null`)으로 바꾼다. §7 의 이름 변경과 같은 지점에서 돈다.
- `editorFontSize`·`terminalFontSize` 는 6~48 로 맞춘다.
- 한 번 정한 `aiProvider` 를 patch 로 "설정 안 됨" 으로 되돌리는 경로는 없다.

## 15~17. (옮김)

저장 형식에 영향이 없는 배치 기록이라 `docs/history/2026-12-22-data-model-ipc-types.md` 로 옮겼다. 뒤 절의 번호는 코드 주석이 가리키므로 그대로 둔다.

## 18. d-27 Welcome 확충 배치 — `Project.last_opened_at` 필드 추가 (영속 스키마 영향, 2026-08-20)

> 계약: `docs/acknowledge/2026-08-20-welcome-page-contract.md` §1.1. `projects/<id>/project.json` 에 필드가 하나
> 늘었다.

- **`Project`(`crates/taide-model/src/project.rs`)에 `last_opened_at: f64` 추가** — 밀리초 epoch(§6 의 f64
  epoch-ms 규칙), `#[serde(default)]` 로 기존(pre-d-27) `project.json` 은 이 필드 없이도 `0.0` 으로
  파싱된다(무마이그레이션, §5). `project_open`(재열기 분기 포함)·`project_activate` 가 대상
  프로젝트의 이 필드를 갱신하고 `save_project` 로 즉시 영속한다.
- **`Project` 가 `derive(Eq)` 를 잃었다** — `f64` 는 `PartialEq` 만 구현하므로(`OpenedFile`/
  `MirrorEntry` 등 기존 f64 보유 타입과 동일 패턴), `Project` 를 `HashMap`/`HashSet` 키로 쓰는
  코드나 `Eq` 를 파생하며 `Project` 를 품는 타입이 있었다면 컴파일이 깨졌을 변경이지만 그런 지점은
  없었다(`PartialEq` 는 유지).
- **신규 조회 커맨드 `project_list_recent() → Vec<Project>`**: 새 영속 타입을 추가하지 않는다 —
  `projects/` 디렉터리 전수를 읽어 기존 `Project` 를 그대로 반환할 뿐이다.
- **§2 디스크 레이아웃**의 `project.json` 설명에 `lastOpenedAt` 을 반영했다(이 절 갱신에 맞춰).

## 19. 사용성 배치 4 — OS 알림 설정 8필드 (`settings.json` 영향, 2026-09-04)

> 계약: `docs/acknowledge/2026-09-04-usability-batch4-contract.md` §A.2-3. 보낼지 말지는
> `crates/taide-notification/src/service.rs` 의 `decide_delivery` 가 정한다.

- **`Settings` 에 플랫 `bool` 8필드 추가** — 전부 `#[serde(default = "default_true")]` 이라
  기존 `settings.json` 은 마이그레이션 없이 "전부 켜짐"으로 읽힌다(§5).
  - `notificationsEnabled` — 마스터 스위치.
  - `notificationsOnlyWhenUnfocused` — TAIDE 창이 하나라도 포커스면 보내지 않는다.
  - `notifyAgentCompleted` · `notifyTaskCompleted` · `notifyGitRemote` · `notifySearchReplace` ·
    `notifyLspInstall` · `notifyError` — 카테고리 6종의 개별 스위치.
- **기본값이 전부 `true` 인 이유**: 카테고리 집합이 이미 "완료성 이벤트"로 좁혀져 있어 (토스트
  전량 미러가 아니다) 켜짐이 유용한 기본값이고, 끄는 쪽이 예외다. 정규화(`sanitize`)는 없다 —
  순수 bool 8개다.
- **설정 필드를 더할 때 함께 고치는 곳** — `SettingsPatch` 의 `Option<bool>` 필드,
  `apply_patch`(`crates/taide-settings/src/service.rs`), gist 업로드 대상
  `settings_to_sync_patch`(`crates/taide-sync/src/service.rs`), 설정 화면.
- **새 영속 파일·디렉토리는 없다.** `NotificationCategory`/`NotificationDelivery`/
  `NotificationSuppressionReason` 은 디스크에 닿지 않는다.

## 20. 사용성 배치 4 — `ProjectDisplay` 필드 추가 (`project.json`·`session.json` 영향, 2026-09-04)

> 계약: `docs/acknowledge/2026-09-04-usability-batch4-contract.md` §D.2. 사이드바 표시 규칙은
> `docs/features/layout-shell.md` 다. §18 과 마찬가지로 **§2 의 영속 스키마를 실제로 건드린다.**

- **신규 타입 `ProjectDisplay { icon, label, color }`**(`crates/taide-model/src/project.rs`) — 세 축 모두
  `Option<String>` 이고 전부 `None` 인 상태가 기본(폴더 아이콘)이다. 구조체 자체와 두 보유 필드가
  전부 `#[serde(default)]` 라, 이 필드가 없던 `project.json`·`session.json` 은 마이그레이션 없이
  기본값으로 읽힌다(§5 의 "필드 추가는 무마이그레이션 흡수" 규칙, §18 `last_opened_at` 과 같은 경로).
- **두 곳에 저장된다** — `Project.display`(`projects/<id>/project.json`, 정본)와
  `ProjectRef.display`(`session.json`, 미러). 미러를 두는 이유는 사이드바가 `project_list` 의
  `ProjectRef[]` 만으로 렌더되기 때문이다 — 미러가 없으면 아이콘 하나를 그리려고 프로젝트당
  `project_get` 을 한 번씩 더 불러야 한다. 동기화 지점은 기존 `root`/`name` 미러와 **같은 한 곳**
  (`service::upsert_project_ref`)이고, 새 동기화 축을 만들지 않았다.
- **값 규격(정본은 `service::set_project_display`)** — `icon` 은 `[a-z0-9-]` 로만 이루어진 ≤64바이트
  이름(앱의 `native/taide-native-app/resources/project-icons` 에 있는 이름. 알 수 없는
  이름은 화면이 폴더 아이콘으로 대신하므로 코어는 **형식만** 검사한다), `label` 은 제어문자
  제거·trim 후 1~4 코드포인트, `color` 는 `lane1`..`lane12`(테마의 `graph.laneN` 재사용 —
  신규 테마 토큰 0). 규격을 벗어나면 `InvalidArgument` + `error.project.displayInvalid` 이고,
  한 축이라도 거부되면 **같은 호출의 유효한 축도 적용되지 않는다**(부분 적용 없음).
- **해제 규약은 설정 도메인과 같다** — `merge_clearable_string`(`crates/taide-settings/src/service.rs`)의
  3상태 규약을 그대로 따른다: 패치에서 **생략(`None`) = 그 축 유지**, **빈 문자열 = 그 축 해제**,
  그 외 = 교체. `label` 만은 정리 후 비는 값(공백뿐인 입력)도 해제로 해석한다 — 보이지 않는
  라벨을 영속화하지 않기 위해서다.
- **닫았다 다시 열어도 보존된다** — `service::open_project` 는 같은 루트의 기존 기록에서 id 를
  재사용하면서 그 기록의 `display` 도 함께 이어받는다(이 배치에서 `find_existing_project_id` 가
  기록 전체를 돌려주는 `find_existing_project_record` 로 바뀌었다). 그렇게 하지 않으면 재열기가
  사용자 지정 표시를 매번 초기화한다.
- **신규 이벤트는 없다** — `project_set_display` 는 기존 `ProjectListChanged` 를 재발행한다
  (`ProjectRef` 가 `display` 를 실어 나르므로 이 이벤트만으로 모든 창이 갱신된다).

## 21. d-60 — 알림 카테고리 `agentAwaitingInput` 설정 1필드 추가 (`settings.json` 영향, 2026-09-15)

> 계약: `docs/acknowledge/2026-09-15-d60-agent-diversification-contract.md` §1.D. §19 의 8필드를 잇는다.

- **`Settings.notifyAgentAwaitingInput`(`bool`, `#[serde(default = "default_true")]`) 1필드 추가** —
  §19 의 8필드와 같은 규약이라 기존 `settings.json` 은 마이그레이션 없이 "켜짐"으로 읽힌다(§5).
  `SETTINGS_SCHEMA_VERSION` 은 1 유지.
- **왜 쪼갰나**: `notifyAgentCompleted` 하나가 "턴이 끝났다" 와 "사용자에게 막혀 서 있다" 를 함께
  덮고 있었다. 전자는 나중에 읽어도 되는 결과고 후자는 답할 때까지 에이전트를 세워 두는 호출이라,
  둘 중 하나만 받고 싶은 사용자가 그 말을 할 수 없었다. `NotificationCategory` 는 6종 → **7종**이
  되고, 카테고리↔스위치 매칭은 종전대로 `decide_delivery` 의 exhaustive match 가 강제한다.
- **함께 고친 곳은 §19 와 같다.**
- **새 영속 파일·디렉토리는 없다.** `BlockedReason`(같은 배치에서 `DetectedAgent` 에 추가된 필드의
  타입)은 디스크에 닿지 않는다.

## 22. d-62 2a — 셸 슬롯 분할 트리·창 크롬 3필드 추가 (`session.json` 영향, 2026-09-15)

> 계약: `docs/acknowledge/2026-09-15-d62-project-split-groups-contract.md` §1.A + §0.1(S-1·S-2·S-3·
> S-5·S-6·S-8). 구현은 `crates/taide-project/src/service.rs` 다.
> 그룹(`ProjectGroup`/`SessionState.groups`)은 이 단계(2a) 범위 밖이었고, §23 에서 들어왔다.

- **`SessionState` 에 3필드 추가** — `shell_slots: Option<ShellSlotTree>`,
  `focused_shell_slot: Option<ShellSlotId>`, `window_chrome: WindowChrome`. 전부
  `#[serde(default)]` 라 **마이그레이션이 없다**(§5 의 필드 추가 규칙, §20 `ProjectDisplay` 와 같은
  경로). `SESSION_SCHEMA_VERSION` 은 1 유지.
- **`shell_slots: None` = "아직 슬롯이 없다"** — 구버전 세션이거나 열린 프로젝트가 0개라는 뜻이다.
  부팅 복원(`project::service::restore_session` → `normalize_shell_slots`)이 전자를
  `active_project` 하나짜리 리프로 **해석**해 주므로, 디스크에 없던 필드가 화면에서는 종전과 똑같은
  단일 셸로 보인다.
- **`ShellSlotId`** 는 `ids.rs` 의 네 번째 string id(`shellslot-<uuid>`)다. 보조 창의
  `AuxWindowLayout.slot: u32`(§8)와는 **다른 개념**이므로 이름을 `windowSlot` 과 분리했다(계약 §0.1
  S-8). 슬롯 리프에만 id 가 있고 split 노드에는 없다 — 크기 저장은 루트부터의 자식 인덱스 경로로
  주소를 잡는다(`session_set_shell_slot_sizes`).
- **`active_project` 의 의미 재정의** — "포커스 셸 슬롯의 프로젝트". 슬롯이 하나뿐일 때의 값은
  종전과 동일하므로 활성 프로젝트를 쓰는 메뉴와 화면의 동작은 그대로다.
- **복원 정규화(§0.1 S-1)** — `normalize_shell_slots` 가 ① `session.projects` 에 없는 projectId 를
  가리키는 리프 제거(형제가 부모 자리로 올라오는 축약), ② 프로젝트가 하나라도 열려 있으면 슬롯이
  최소 1개가 되도록 재구성, ③ `focused_shell_slot`/`active_project` 가 실재하는 리프를 가리키도록
  재계산을 매 복원·매 close 에서 수행한다. 손으로 고친 `session.json` 이나 앱이 꺼진 사이 사라진
  프로젝트 기록도 이 경로에서 흡수된다.
- **`window_chrome` 는 `ProjectLayout.shell_view` 에서 부팅 1회 승격된다(§0.1 S-6)** — 창 단위 축
  (zen·사이드바 아이콘 레일)이 프로젝트별로 저장돼 있어 포커스 전환 때마다 깜빡이던 문제의 이전.
  `service::promote_legacy_window_chrome` 이 (a) `session.window_chrome` 이 아직 기본값이고
  (b) 어떤 레이아웃의 `shell_view` 에 값이 있을 때만 활성 프로젝트(없으면 목록 순서 첫 보유자)의
  값을 세션으로 옮기고, **모든 레이아웃의 두 축을 비운다**. 비우지 않으면 사용자가 Zen 을 껐을 때
  세션 값이 다시 기본값이 되어 다음 부팅에 낡은 값이 되살아난다. 비워진 레이아웃은
  `dirty_layouts` 에 올려 기존 2초 flush 가 저장한다.
  `ProjectLayout.shell_view` 의 **필드 자체는 남는다**(하위 호환) — 읽기 경로만 세션으로 옮겼고,
  이 구조체는 앞으로 슬롯 로컬 축(explorer 접힘·Problems 열림)을 담는다.
- **승격의 트레이드오프 — 승격되지 않는 값(렌즈 검토 S-102)**: 세션으로 올라가는 것은 **한
  프로젝트의 값 1벌**뿐이고, 승격 시점에 열려 있던 **나머지 프로젝트의 레거시
  `zen`/`sidebar_collapsed` 는 병합되지 않고 함께 초기화된다**. 예: 활성 프로젝트 A 는 레일만 접어
  뒀고 프로젝트 B 에서만 Zen 이었다면, 승격 결과는 A 의 값이고 B 의 Zen 은 사라진다(부팅 후 B 슬롯은
  Zen 이 아니다). 두 축이 이제 **창 단위 단일 값**이라 N 벌을 무손실로 합칠 방법이 없고, OR 병합
  (하나라도 켜져 있으면 켬)은 "한 프로젝트에서만 Zen 이었는데 부팅하니 창 전체가 Zen" 이라는 더
  놀라운 결과가 된다. 되돌릴 값이 UI 토글 2개뿐인 **1회성 이행**이라 마이그레이션·백업 없이
  수용한다.
- **승격 시점에 세션에 없던(닫혀 있던) 프로젝트의 `layout.json` 은 비워지지 않는다** — 그 두 축을
  읽는 경로가 사라졌으므로 평소엔 무해하지만, 사용자가 이후 `window_chrome` 두 축을 **모두 기본값으로
  되돌린 상태**에서 그 프로젝트를 다시 열면 다음 부팅의 승격 조건이 재성립해 그 낡은 값이 올라올 수
  있다. 이행 창 한정이고, 사용자가 Zen/레일을 한 번이라도 켜 두면 더는 발생하지 않는다.
- **갱신(2026-12-23) — 위 승격 세 항목보다 우선한다.** 승격은 `session.json` 에 `windowChrome` 이 **아예
  없을 때만**(`service::predates_window_chrome`) 돌고 `zen` 만 옮긴다. `sidebar_collapsed` 는 지금도 쓰는
  프로젝트별 탐색기 접힘이라 옮기지도 비우지도 않는다. 전에는 창 크롬이 기본값이면 부팅마다 승격해서, ⌘B 로
  접은 사이드바가 다시 켤 때 레일 숨김으로 바뀌었다. `restore_session` 은 숨겨진 채 저장된 레일을 다시 보이게
  한다. 저장 형식은 그대로다.
- **새 파일·디렉토리는 없다.** 슬롯 트리는 `session.json` 안에서만 산다. 프로젝트별 레이아웃·버퍼
  미러·LSP 세션 스코프는 전부 무변경이다(계약 §0 의 "슬롯 분할에서 무변경" 행).

## 23. d-62 2c — 프로젝트 그룹 1필드 추가 (`session.json` 영향, 2026-09-16)

> 계약: `docs/acknowledge/2026-09-15-d62-project-split-groups-contract.md` §1.A(그룹 절) + §0.1 S-7.
> 구현은 `crates/taide-project/src/service.rs` 다.

- **`SessionState` 에 1필드 추가** — `groups: Vec<ProjectGroup>`. `#[serde(default)]` 라
  **마이그레이션이 없다**(§5 의 필드 추가 규칙, §22 의 슬롯 3필드와 같은 경로). `SESSION_SCHEMA_VERSION`
  은 1 유지고, 그룹이 없던 세션은 빈 목록으로 읽힌다. **새 파일·디렉토리는 없다** — 그룹은
  `session.json` 안에서만 산다.
- **`ProjectGroupId`** 는 `ids.rs` 의 다섯 번째 string id(`group-<uuid>`)다.
- **소유 관계**: `session.projects` 가 계속 **열림 여부와 전역 사이드바 순서의 단일 진실**이고,
  `ProjectGroup.members` 는 소속 집합일 뿐이다. 사이드바는 그룹 헤더 아래에 멤버를 그리고, 어느 그룹에도
  없는 프로젝트를 "미분류" 로 둔다(계약 §1.C).
- **닫아도 남고, forget 하면 빠진다(§0.1 S-7)** — 그룹은 "열 수 있는 것" 의 조직화라 `project_close`
  는 멤버십을 건드리지 않는다. 멤버를 지우는 유일한 경로는 `service::forget_recent_projects` 로,
  `projects/<id>/` 레코드를 **실제로 지운** id 만 모든 그룹의 `members` 에서 빼고 그때만
  `session.json` 을 다시 쓴다. 그래서 멤버십의 어휘는 "디스크에 레코드가 있는 프로젝트" 이고,
  `project_group_create`/`set_members` 는 레코드 없는 id 를 거부한다
  (`error.projectGroup.memberUnknown`).
- **한 프로젝트는 한 그룹에만 속한다** — 멤버 지정은 그 프로젝트를 이전 그룹에서 빼낸다. 같은 프로젝트를
  두 헤더 아래 그리지 않기 위해서이고, 계약 §0.1 U-6 의 "그룹에서 제거" 가 그룹을 지목하지 않아도 되는
  이유다.
- **`color` 는 `ProjectDisplay` 팔레트 재사용** — `graph.lane1..lane12` 토큰 이름(§20 과 같은
  allow-list). 새 테마 토큰이 필요 없다.
- **복원 시 그룹 정규화는 없다** — 슬롯 트리와 달리 부팅 때 `members` 를 디스크와 대조하지 않는다.
  그러려면 닫혀 있는 프로젝트까지 매 부팅 전수 확인해야 하고, 멤버가 가리키는 레코드는 forget 이외의
  경로로는 사라지지 않는다. 손으로 지운 `projects/<id>/` 가 남긴 멤버는 다음
  `project_forget_recent` 나 멤버 재지정에서 정리된다.
