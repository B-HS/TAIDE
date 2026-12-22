# 이전 데이터 모델 문서의 10절과 14~17절

> 옮긴 날짜: 2026-12-22. `docs/data-model.md` 에서 디스크에 저장되지 않는 IPC 타입 목록(10절)과, 저장 형식에 영향이 없다고 확인한 배치 기록(14~17절)을 그대로 옮긴 것입니다.
> 저장 형식에 관한 내용(14절의 설정 값 보정)은 현행 문서의 14절에 다시 적었습니다.
> 여기의 `src/`·`src-tauri/`·`bindings.ts` 경로는 원격 브랜치 `old-taide` 기준이고, `docs/ipc-contract.md` 는 `docs/history/2026-12-22-ipc-contract-tauri.md` 로 옮겼습니다.

---

## 10. Wave A~I 신규 도메인 타입 — 비영속 IPC 타입 (참고 인벤토리)

> 아래는 디스크에 쓰이지 않는 요청/응답 DTO다. 커맨드 시그니처·이벤트의 정본은
> `docs/ipc-contract.md`(도메인별 §3) · 각 `docs/features/*.md` 이며, 여기서는 캠페인 문서 정합화
> 범위에 맞춰 타입 셰이프만 실측 대조해 둔다.

### 10.1 태스크 러너 — `Task`/`TaskSource` (Wave E)

```rust
enum TaskSource { Npm, Make, Cargo }               // TS: "npm" | "make" | "cargo"
struct Task { label: String, command: String, source: TaskSource, cwd: String }
```

- `task::commands::detect_tasks(projectId)` 가 매 호출 `package.json`/`Makefile`/`Cargo.toml` 을 훑어
  즉석에서 만들어내는 순수 파생값이다. 저장·캐시하지 않는다 — 재시작 후에도 다시 감지된다.

### 10.2 git 신규 타입 (Wave C 3-way·hunk·revert·tag·파일히스토리, Wave G/H AI 커밋 메시지)

```rust
struct ConflictSides { base: Option<String>, ours: Option<String>, theirs: Option<String>, workdir: String }  // Wave C
struct CommitFile    { path: String, abs_path: String, orig_path: Option<String>, orig_abs_path: Option<String>, kind: GitChangeKind }  // Wave C, abs_path/orig_abs_path 는 T0 감사 #18(§13)
struct TagInfo        { name: String, target: String, message: Option<String>, annotated: bool }              // Wave C
struct TagCreateOptions { message: Option<String>, annotated: bool }                                            // Wave C
struct RevertOutcome  { conflicted: bool, conflicted_paths: Vec<String>, conflicted_abs_paths: Vec<String> }    // Wave C, conflicted_abs_paths 는 T0 감사 어드버서리얼 검증(§13)
struct StagedDiffText { diff_text: String, truncated: bool, skipped_files: Vec<String>, used_fallback: bool }  // Wave G, used_fallback 은 Wave H
```

- `ConflictSides` 는 index stage 1/2/3(ancestor/ours/theirs) blob + workdir 현재 내용을 함께 준다
  (`git_conflict_sides`). add/add 충돌처럼 base 가 없는 경우는 `None`.
- `RevertOutcome.conflicted_paths` 는 revert 가 충돌로 끝났을 때 다음 상태 새로고침을 기다리지 않고
  바로 첫 충돌 파일로 안내하기 위한 필드(repo-relative, `git2` 인덱스 경로 그대로). `conflicted_abs_paths`
  는 그 절대경로 동봉본(workdir 루트 join) — `CommitFile`/`StatusRow` 의 `abs_path` 와 동일한 이유로,
  파일 도메인 진입점(`file_open` 경유 `onOpenFile`)에 상대경로를 그대로 넘기면 안 되기 때문이다.
- `StagedDiffText.used_fallback` 은 staged 델타가 0건이라 HEAD↔워킹트리(untracked 포함) 전체 diff 로
  대체됐다는 표시(Wave H, `2026-08-16-wave-h-keymap-contract.md` §3.4). AI 커밋 메시지 생성
  (`ai_commit_message`, §10.4) 의 유일한 소비처다.

### 10.3 `SearchMatch` (Wave D) — §9.3 의 영속 `SearchQuery` 와 대비되는 비영속 결과

```rust
struct SearchMatch {
    path: String, line: u32, column: u32, preview: String, match_start: u32, match_end: u32,
    before: Vec<String>,  // SearchQuery.context_lines 만큼, 기본 0 이면 항상 빈 배열
    after: Vec<String>,
}
```

- `column`(1-based)·`match_start`/`match_end`(0-based, `preview` 안 오프셋)은 T0 감사 #23(§13)
  이후 UTF-16 코드유닛 단위다(이전엔 Rust UTF-8 바이트 오프셋을 그대로 흘려보내 한글 등 비 ASCII
  텍스트 뒤 매치의 좌표가 실제보다 커졌다).

### 10.4 AI 요청/응답 (Wave G — Inline Edit·AI 커밋 메시지, `AiInlineComplete*`(auto-tab)는 캠페인 이전부터 존재해 제외)

```rust
struct AiInlineEditRequest  { request_id, owner: String, provider: Option<AiProviderId>, model: Option<String>,
                               selection, instruction, language, file_path, prefix, suffix: String }
struct AiCommitMessageRequest  { request_id, owner: String, provider: Option<AiProviderId>, model: Option<String>,
                                  diff_text, recent_commits: String }
struct AiTextResponse { request_id: String, text: Option<String> }  // d-37 — 세 커맨드(auto-tab 포함) 공용
```

- `provider`/`model` 이 없으면 `Settings.ai_provider`/`ai_model`(§7)을 기본값으로 쓴다.
- 프롬프트 렌더링에는 §9.2 의 `AiInlineEditPromptTemplate`/`AiCommitMessagePromptTemplate` 을 쓴다.

### 10.5 `AuxiliaryWindowInfo` (Wave I) — `open_auxiliary_window` 의 반환값, §8 의 영속 `AuxWindowLayout` 과는 다른 타입

> X-A 배치(2026-08-19)에서 이 타입을 직접 노출하던 `window_open_auxiliary` 커맨드가 중복으로
> 제거됐다(`docs/ipc-contract.md` §"Wave I 계약 확정 추가"). 코어 함수 `open_auxiliary_window` 는
> `layout_move_tab_to_window` 의 `newAuxiliary` 경로와 부팅 시 보조 창 복원에서 내부적으로 계속
> 쓰이지만, 그 반환값을 커맨드 응답으로 그대로 넘기는 IPC 표면이 없어져 이 타입은 이제
> `bindings.ts` 에 생성되지 않는 순수 Rust 내부 타입이다.

```rust
struct AuxiliaryWindowInfo { label: String, project_id: ProjectId, window_slot: u32 }
```

- `label`(Rust 가 발급하는 `editor-<n>` OS 창 라벨)은 이 반환값에만 있고 §8 의 `AuxWindowLayout` 에는
  없다 — 레이아웃은 `slot`(프로젝트 범위 논리 id)만 기억하고, OS 창 라벨과의 매핑은 런타임
  `WindowStore` 가 들고 있다가 창이 닫히면 버려진다(영속되지 않음).

## 14. T1 정비 1차 배치 — Settings 타입 좁히기·프로젝트 종료 자원 회수 (2026-08-18)

> 계약: `docs/acknowledge/2026-08-18-audit-t1-batch1-contract.md` §1(T1-B·T1-J). 감사 근거:
> `docs/quality-assurance/2026-08-18-architecture-audit.md`(R5#3~#5·R5#9·R5#11·X1#7·X1#18·R4#7).
> IPC 시그니처·이벤트 카탈로그 영향은 `docs/ipc-contract.md`, 자원 회수 전체 목록의 정본은
> `docs/architecture.md` §6.3 — 이 절은 **영속 스키마·타입**에 한정한다.

- **`Settings`/`SettingsPatch` 열거형 5필드를 `Option<String>` → specta union 으로 좁힘**(T1-B
  핵심): `editorRenderWhitespace`(`"none" | "boundary" | "selection" | "all"`)·
  `editorCursorStyle`(`"line" | "block" | "underline"`)·`editorCursorBlinking`(`"blink" | "smooth" |
  "phase" | "expand" | "solid"`)·`terminalCursorStyle`(`"bar" | "block" | "underline"`) 4필드는 새
  Rust enum(`domain::settings::types::Editor{RenderWhitespace,CursorStyle,CursorBlinking}`·
  `TerminalCursorStyle`, 전부 `#[default]` variant 보유 — `Settings` 필드는 `#[serde(default)]`
  라 optional). `aiProvider`(`AiProviderId | null`, 기본값 없음)는 새 enum 을 만들지 않고 `ai_*`
  커맨드가 이미 쓰던 `domain::ai::types::AiProviderId`(`ollamaCloud | codex | omlx`)를 재사용한다.
  프론트 소비처(에디터·터미널·설정 화면) 9곳의 `as EditorRenderWhitespace` 류 캐스트가 전부
  제거됐다 — monaco/xterm 옵션 prop 타입과 값 집합이 완전히 동일해 매핑 함수 없이 구조적으로
  호환된다.
- **하위호환 — 디스크/동기화 페이로드의 out-of-range 값**: 타입이 문자열에서 enum 으로 좁혀지며
  "허용 밖 문자열이면 기본값으로 보정"이라는 기존 런타임 검증(`sanitize_enum`/
  `sanitize_optional_enum`)이 애초에 표현 불가능한 값을 막아 무의미해졌다. 대신
  `settings::service::sanitize_legacy_settings_values` 가 **타입 파싱 이전** raw JSON 단계에서
  이 5필드의 out-of-range/빈 문자열 값을 정규화한다(4개 열거형은 각자의 기본값, `aiProvider` 는
  `null`) — `migrate_legacy_ai_provider_keys`(§7)와 같은 경계(`read_settings_file`·
  `parse_settings_json`·`sync::service::parse_synced_payload`)에 나란히 적용돼, 이 narrowing
  이전에 저장된 `settings.json`이나 다른 빌드가 쓴 동기화 gist 도 그대로 로드된다. 회귀 테스트:
  `settings/service.rs`
  `손으로_편집된_settings_파일의_잘못된_값은_로드시_보정되어_재저장된다`.
- **`SettingsPatch.aiProvider` 의 병합 규약이 달라짐**: `Option<String>` 이던 시절엔 다른 5개
  clearable 문자열 필드(§13 #22)와 같은 "생략=유지·`Some(\"\")`=해제" 3상태 규약 후보였지만,
  `Option<AiProviderId>` enum 에는 "빈 문자열" 이 없다 — `apply_patch` 는 단순
  `patch.ai_provider.or(existing)` 로 병합하고, 한 번 설정된 provider 를 patch 로 명시적으로
  "설정 안 됨" 으로 되돌리는 경로는 여전히 없다(narrowing 이전과 동일한 갭, R5#1 문서화 그대로).
- **폰트 크기 범위 통일**(R5#4): `editorFontSize`/`terminalFontSize` 는 Rust 가 그동안 보정을
  전혀 하지 않았고 프론트는 `settings-view.tsx` 로컬 8–32 와 `shared/constants/code-font-size.ts`
  6–48 두 범위가 따로 있었다. `settings::service::sanitize` 가 이제 둘 다 `FONT_SIZE_MIN=6`/
  `FONT_SIZE_MAX=48`(zoom 스테퍼가 실제로 import 하던 쪽)로 clamp 하고, `settings-view.tsx` 는
  로컬 8–32 상수를 지우고 같은 `code-font-size.ts` 상수를 가져다 쓴다 — 세 벌이 한 벌로 수렴.
- **`agentStatusBadgeEnabled`/`ideAutoOpenDiff` 기본값 드리프트 제거**(R5#5): 두 필드 모두 Rust
  `Default`(`default_true()`)는 `true` 인데 `settings-view.tsx` 의 `??` 폴백은 `false` 였다(설정을
  한 번도 저장하지 않은 상태에서 Rust 기본값과 화면 표시가 반대였던 결함). 폴백을 `?? true` 로
  정정해 Rust `Default` 를 유일한 정본으로 삼는다 — 디스크에 저장된 `Settings` 자체는 항상 명시
  값을 갖고 있으므로(`#[serde(default)]`) 이 드리프트는 "아직 한 번도 저장 안 된 세션의 화면
  표시"에만 영향이 있었다.
- **`Settings` 필드 집합·테마 토큰 목록 파리티 테스트 신설**(R5#3·R5#9, 회귀 방지 — 새 필드/스키마
  없음): `settings/types.rs`
  `settings_필드_집합은_rust와_bindings_ts에서_일치한다` 가 `Settings::default()` 의 실제
  직렬화 키 집합과 생성된 `bindings.ts` 의 `Settings` 타입 필드 집합을 비교하고, `theme/service.rs`
  `테마_토큰_목록은_rust와_theme_tokens_ts에서_일치한다` 가 `COLOR_NAMESPACES`/`SYNTAX_TOKENS`/
  `TERMINAL_TOKENS`(약 200개 시맨틱 키)를 `src/entities/theme/theme-tokens.ts` 와 비교한다. 둘 다
  현재 상태에서 통과 — 미러 드리프트를 사후 감지하는 강제 장치가 이번에 처음 생겼다는 것이 변경의
  본질이다.
- **X1#18 — specta `_Serialize`/`_Deserialize` 분할 실제 인벤토리**: §9.1(위)이 이 분할을
  `SnippetEntry`/`SnippetFile` 2종만 기록하고 "두 절반은 현재 동일"이라 단정했던 것을 실측으로
  정정한다. 현재 `bindings.ts` 에서 실제로 쪼개지는 타입은 **7종**:
  `ResolvedLocale`·`ResolvedTheme`·`SnippetEntry`·`SnippetFile`·`Theme`·`TokenColorRule`·
  `TokenColorSettings`(전부 중첩된 `#[serde(untagged)]`/`Option<Vec<...>>` 필드가 원인으로 보임 —
  §9.1 이 짚은 것과 같은 현상). 실측(`bindings.ts` 직독)으로 둘로 나뉜다 — **5종**(`ResolvedLocale`·
  `SnippetEntry`·`SnippetFile`·`TokenColorRule`·`TokenColorSettings`)은 두 절반의 필드 구성이
  완전히 동일하지만, **`Theme`·`ResolvedTheme` 2종은 감사가 짚은 것보다 넓다** — `_Serialize`
  절반에서는 필수(`?` 없음), `_Deserialize` 절반에서는 옵셔널(`?`)인 필드가 `ResolvedTheme` 은
  5개(`syntaxOverrides`·`warnings`·`author`·`license`·`source`), **`Theme` 은 8개**
  (`extends`·`palette`·`colors`·`syntax`·`terminal`·`author`·`license`·`source` — 감사 X1#18 은
  `ResolvedTheme` 만 지목했으나 같은 비대칭이 `Theme` 에도 그대로 있다)로 갈린다. 프론트가 이
  타입들을 소비할 때(`theme_resolve`/`theme_get`/`theme_save` 등) 이 필드에 옵셔널 체이닝 없이
  접근하면 유니온의 `_Serialize` 절반만 만족해 타입 에러가 나거나, 반대로 `_Deserialize` 절반을
  가정하면 런타임엔 항상 채워져 있는 필드를 불필요하게 옵셔널 취급하게 된다 — 기능상 결함은
  아니지만 `ipc-contract.md`(§7.10-W7 `Theme`/`ResolvedTheme` 언급 포함)의 단순화된 표기가 이
  비대칭을 가려 왔다.
- **`GitStore`/`TreeStore` 프로젝트 종료 회수**(T1-J, R4#7): 두 스토어 모두 영속 스키마가 아니라
  런타임 캐시(`AppState` 밖의 별도 Tauri managed state)라 이 문서의 타입 표에는 애초에 없었다 —
  `project_close` 가 `GitStore::remove`/`TreeStore::remove` 로 캐시 엔트리만 지운다(재오픈 시
  다시 채워짐). 전체 회수 목록의 정본은 `architecture.md` §6.3 — **asset 프로토콜 접근이
  회수되지 않는다는 이 시점의 설명은 T1 2차(§15)에서 뒤집혔다**: 이제 매 요청마다 `AppState::
  projects` 를 직접 조회해 판정하므로 별도 회수 단계 자체가 필요 없다.

## 15. T1 정비 2차 배치 — 영속 스키마 영향 없음 확인 (2026-08-19)

> 계약: `docs/acknowledge/2026-08-18-audit-t1-batch2-contract.md`(T1-G·asset scope 재등록·T1-F).
> 감사 근거: `docs/quality-assurance/2026-08-18-architecture-audit.md`(C1·C10). **이 배치는
> 영속 스키마(`settings.json`·`layout.json`·미러 등, §2 디스크 레이아웃)를 전혀 건드리지 않는다**
> — 아래는 그 확인 근거를 남기는 절이다.

- **T1-G(remote 보안 헤더·http 클라이언트·shell 임시 파일 권한·lsp manifest 캐시·`ai_inline_complete`
  바이트 상한)**: 전부 응답 헤더·프로세스 내부 캐시·파일시스템 권한 비트·요청 크기 검증이다.
  디스크에 쓰는 새 파일도, `Settings`/`Layout` 등 기존 영속 타입의 필드 변경도 없다. 상세는
  `ipc-contract.md` "T1 정비 2차 배치" 절.
- **asset scope 재등록(X1#7)**: 판정 기준을 append-only Tauri 스코프에서 `AppState::projects`
  (이미 존재하는 런타임 상태, §1 "상태의 세 층위" 기준 **세션 스코프**)로 옮겼을 뿐, 새 저장
  구조를 추가하지 않았다. 프로젝트 목록 자체(`Project { id, root, name, capabilities }`)의 영속
  스키마(§3)는 무변경.
- **T1-F(레이어 이동)**: 프론트 컴포넌트 파일 12개의 디렉터리 이동 + import 경로 갱신이다.
  런타임 상태·영속 데이터와 무관.

## 16. T1 정비 3차 배치 — 세션 스코프(§1) 타입에 `owner`/`generation` 필드 추가, 영속 스키마 무영향 (2026-08-19)

> 계약: `docs/acknowledge/2026-08-19-audit-t1-batch3-contract.md`(T1-C·T1-D·T1-A 잔여). 감사 근거:
> `docs/quality-assurance/2026-08-18-architecture-audit.md`(C3·C4·C5). **이 배치도 영속 스키마
> (`settings.json`·`layout.json`·미러 등, §2)를 전혀 건드리지 않는다** — 변경 전부가 §1 "상태의 세
> 층위" 기준 **세션 스코프**(프로세스 재시작 시 사라지는 런타임 상태)의 IPC 타입/필드다.

- **§10.4 AI 요청 타입에 `owner: String` 추가(R6#20)**: `AiInlineEditRequest`/`AiCommitMessageRequest`
  (그리고 §10.4 표에서 제외됐던 `AiInlineCompleteRequest`, auto-tab)에 각각 `owner: String` 필드가
  붙는다 — Rust `AiRequestStore` 의 키가 `requestId` 단독에서 `(owner, requestId)` 복합으로 바뀌었기
  때문이다. `AiInlineEditResponse`/`AiCommitMessageResponse`(응답 쪽, 2026-08-19 시점)는 무변경 —
  이후 d-37(2026-08-25)로 이 둘과 `AiInlineCompleteResponse`가 `AiTextResponse` 하나로 통합됐다
  (§10.4). 세션 스코프
  (`AiRequestStore` 는 진행 중 요청만 잠깐 들고 있는 인메모리 맵)라 §3 핵심 타입에는 등재하지 않는다.
- **IDE 선택영역 타입(§10 인벤토리엔 없었음)에 `owner: String` 추가(R6#12)**: `IdeSelectionInput`
  (`domain::ide::types`)에 `owner: String` 이 붙는다. `IdeStore.current_selection` 자체의 저장
  형태(창별 슬롯이 아니라 여전히 전역 단일 슬롯)는 무변경 — `owner` 는 그 슬롯에 쓸지 말지를 가르는
  게이트(원격 고정 라벨이면 no-op)로만 쓰인다. 상세는 `ipc-contract.md` "T1 정비 3차 배치" 절.
- **검색 세션(§10.3 `SearchMatch` 의 상위 세션 개념, 영속 타입 아님)에 `owner` 스코프 추가(R7#8)**:
  Rust `SearchStore` 의 키가 `sessionId` 단독에서 `(owner, sessionId)` 복합으로 바뀐다 — 새 영속/IPC
  *타입* 필드 추가가 아니라 `search_run`/`search_cancel` 커맨드 인자에 `owner` 가 하나 늘어난 것.
- **LSP 세션 상태 이벤트에 `generation: u32` 추가(R7#1)**: `LspSessionStatusChanged` 이벤트와
  `lsp_sessions` 폴링 응답 타입(`LspSessionInfo`, §10 인벤토리엔 없었음) 모두 `generation: u32` 를
  얻는다 — 어느 쪽도 디스크에 쓰이지 않는 순수 런타임 신호다(자동 크래시 재시작 횟수 카운터, 세션
  자체와 함께 사라진다).
- **LSP 세션의 워크스페이스 root 집합(R7#7)**: Rust `SessionEntry.roots: Vec<(String, u32)>` (root →
  참조 카운트)는 배치 이전부터 있던 필드고, 이번 배치는 **렌더러 세션 키에 root 를 추가**해 이
  기구를 실제로 쓰게 만들었다. 어느 쪽이든 `LspStore`(세션 맵) 안의 런타임 상태일 뿐, 프로젝트가 실제로
  여는 워크스페이스 root 자체는 기존과 같은 방식(프로젝트 열기 시점의 파일시스템 스캔)으로 결정되어
  어떤 영속 스키마에도 새로 등재되지 않는다.

## 17. X-A 배선 + 소규모 잔여 청소 배치 — 영속 스키마 무영향 (2026-08-19)

> 계약: `docs/acknowledge/2026-08-19-xa-wiring-cleanup-contract.md`. 전체 커맨드/이벤트 카탈로그는
> `docs/ipc-contract.md`(§"X-A 배선 + 소규모 잔여 청소 배치" 절)가 정본이다. 이 배치도 §2 의 영속
> 스키마(`settings.json`·`layout.json`·미러 등)를 전혀 건드리지 않는다 — 전부 세션 스코프 런타임
> 상태 또는 커맨드 인자 형태 변경이다.

- **`AppState::self_writes`(신설, `infra::self_write::SelfWriteTracker`)**: `HashMap<PathBuf, Instant>`
  기반 인메모리 TTL 캐시 — 어떤 파일에도 영속되지 않고 앱 재시작 시 그냥 비어서 시작한다. `FsChange`
  의 `from_app: bool` 필드 자체는 신설이 아니다(기존 타입 그대로) — 이전엔 이 필드가 항상 `false` 로
  고정된 상수였고, 이번 배치가 실제 값을 채우기 시작했을 뿐이라 타입 모양은 무변화다.
- **`TerminalCwdChanged{ sessionId, cwd }`**: 타입 모양 무변화(§10 인벤토리 기준) — 이전엔 발행 지점이
  없어 죽은 타입이었고, 이번 배치가 실제로 값을 채워 발행하기 시작했다. `SessionEntry.cwd`(런타임,
  세션과 함께 사라짐)가 그 값의 보관처다.
- **`lsp_report_reinitialize_failure(sessionId, generation) → Result<null, AppError>`(신규 커맨드)**:
  새 영속/세션 타입을 추가하지 않는다 — 응답이 성공하면 §16 에서 이미 기술한 기존
  `LspSessionStatusChanged{ sessionId, status, lastError, generation }` 이벤트가 그대로 재사용되어
  `status: Crashed`/새 `lastError` 문구로 재발행된다.
- **`AuxiliaryWindowInfo`**: 이 타입을 직접 반환하던 `window_open_auxiliary` 커맨드가 중복으로
  제거되며(§10.5) 이제 어떤 커맨드 응답에서도 도달하지 않는다 — 타입 정의 자체(Rust 쪽)는 남아
  있지만 `bindings.ts` 에는 더 이상 생성되지 않는다. 영속 스키마(§8 `AuxWindowLayout`)와는 원래도
  별개 타입이라 그쪽엔 영향이 없다.
- **`tree_rows` 의 `limit: u32 → Option<u32>`**: 커맨드 인자 타입 변경(§1.3(7)) — 반환 타입
  `TreeRowPage` 는 무변화. 영속 스키마 없음(트리 캐시는 `TreeStore` 인메모리).
