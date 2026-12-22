# remove-tauri-code 2/3 — 원본을 읽던 검사의 고정 (pinned-originals)

> 작성: 2026-12-22 · lane `lane/remove-tauri-code` · 기준 커밋 `4e1b6c59`(앞 묶음 shared-tests 의 미커밋 변경 위에서 작업)
> 대상: rp-ts-tables, rp-tauri-source, rp-snippet-oracle
> 근거: `docs/acknowledge/2026-12-22-native-direct-release-without-beta.md`, `docs/handoff/native-completion/20-gates-31-33.md` 33-2, lane 지시의 메인 채택 결정 2·3·4번

## 1. 결과 요약

| 대상 | 결과 |
| --- | --- |
| rp-ts-tables | TS 원본을 컴파일 때 읽던 검사 7건을 fixture 4개와 비교하도록 바꿨습니다. TS 글을 읽던 파서는 모두 지웠습니다 |
| rp-tauri-source | 검사 파일 10개에서 `src-tauri` 소스 글을 읽는 단언을 지웠습니다. 검사 5건은 공용 crate 쪽 단언만 남기고 이름을 바꿨고, 5건은 남는 단언이 없어 지웠습니다 |
| rp-snippet-oracle | bun 으로 Monaco 를 실행하던 검사 6건을 fixture 6개와 비교하도록 바꿨습니다. 사례 수는 그대로입니다 |
| 완료 조건 `rg` | `native`·`crates` 에서 vendor 를 포함해 0건 |

제품 코드는 바꾸지 않았습니다. 바뀐 것은 검사, fixture, `crates/taide-theme/Cargo.toml` 의 dev-dependencies, 루트 `Cargo.lock`, 문서와 생성 스크립트입니다.

이 작업에서 **native 앱에 v0.3.0 의 주기 레이아웃 저장이 없다는 것**을 찾았습니다(3.2절). 제품 동작을 바꾸는 일이라 고치지 않았습니다.

## 2. rp-ts-tables

### 2.1 fixture

| fixture | 원본 | 쓰는 검사 |
| --- | --- | --- |
| `crates/taide-theme/tests/fixtures/theme-tokens-v0.3.0.json` | `src/entities/theme/theme-tokens.ts` | `crates/taide-theme/src/service.rs::테마_토큰_목록은_rust와_theme_tokens_ts에서_일치한다`, `native/taide-native-ui/src/theme-editor-tests.rs::native_theme_editor는_원본_token_순서를_보존한다` |
| `crates/taide-theme/tests/fixtures/theme-convert-tables-v0.3.0.json` | `src/shared/lib/theme-convert/` 의 `ui-token-vocabulary.ts`·`state-distinctness-pairs.ts`·`component-contrast-pairs.ts`·`contrast.ts` | `service.rs::상태색_구별성_쌍_표는_ts_정본과_일치한다`·`컴포넌트_대비_쌍_표는_ts_정본과_일치한다`, `crates/taide-theme/src/convert/tests.rs::어휘와_쌍_표는_rust_필수_키와_ts_정본과_일치한다` |
| `native/taide-native-ui/tests/fixtures/project-icon-names-v0.3.0.json` | `src/shared/icons/project-icon-registry.ts` | `native/taide-native-ui/src/glyph-icons-tests.rs::프로젝트_아이콘_id는_원본_카탈로그와_같은_순서의_같은_목록이다` |
| `native/taide-native-ui/tests/fixtures/monaco-key-names-v0.3.0.json` | `src/shared/lib/monaco/monaco-keybinding.ts` | `native/taide-native-ui/src/keymap-settings-tests.rs::monaco_바인딩_가능_키_집합은_원본_monaco_key_code_표와_같다` |

- 기준 커밋은 `326d5a35`(v0.3.0)이고 fixture 머리에도 적었습니다. 원본 7개는 `326d5a35` 와 `4e1b6c59` 사이에 바뀌지 않았습니다(`git diff --stat` 에 없음).
- 생성 명령: `bun /Users/woka/personal-repo/TAIDE-lanes/remove-tauri-code/docs/utils/2026-12-22-native-ts-table-fixtures.mjs`. 메인 작업 트리의 원본 모듈을 import 해 값을 꺼냅니다. export 하지 않는 두 상수(`MIN_CONTRAST_RATIO`, `MONACO_KEY_CODE`)는 선언의 값 부분만 잘라 평가합니다. 메인 작업 트리에서 `src/` 가 없어진 뒤 다시 만들려면 `old-taide` worktree 를 만들고 스크립트의 `ORIGINAL_ROOT` 를 그 경로로 바꿉니다.
- 대조: 메인 작업 트리의 원본 7개가 `git show 326d5a35:<경로>` 와 글자까지 같음을 확인했고, 지운 Rust 파서와 같은 규칙으로 그 글에서 다시 뽑은 값이 fixture 와 모두 같습니다(네임스페이스 21·구문 토큰 31·터미널 토큰 20, 상태색 쌍 50, 컴포넌트 쌍 36, 아이콘 56, 키 74, 상수 4).

### 2.2 달라진 비교

- `어휘와_쌍_표는…` 의 구문 토큰은 이전에 원본 글에 `<토큰>: [` 이 들어 있는지만 봤습니다. 지금은 토큰 목록 전체를 순서까지 비교합니다.
- `native_theme_editor는…` 은 네임스페이스와 토큰을 한 줄로 편 목록 대신 네임스페이스별 목록으로 비교합니다. 비교하는 값과 순서는 같습니다.
- 검사 이름은 바꾸지 않았습니다. 기능표와 이전 QA 가 이 이름을 가리킵니다.
- 원본 파일을 다시 읽는다고 적힌 `service.rs` 의 주석과, 지워진 스크립트(`bun run themes:repair-*`)를 실행하라는 주석 2곳을 지금 상태에 맞게 고쳤습니다.

### 2.3 fixture 로 만들지 않은 것

`crates/taide-runtime/tests/agent_hook_action_owner.rs` 는 생성된 `src/shared/api/bindings.ts` 에 함수 3개의 시그니처 문자열이 있는지만 봤습니다. Rust 쪽 표와 비교하는 검사가 아니라 Tauri IPC 바인딩의 확인이므로 fixture 로 고정하면 상수끼리 비교하게 됩니다. 그래서 지웠습니다. 세 action 의 입력과 반환 형태는 같은 파일과 `agent_hook_actions_runtime.rs` 의 동작 검사가 직접 호출해 확인합니다.

### 2.4 의존

`regex` 는 지운 파서만 쓰던 dev-dependency 라 `crates/taide-theme/Cargo.toml` 에서 뺐습니다. `crates/taide-model/tests/taide_model_extraction.rs::metadata_수집은_일반과_dev_의존_kind를_모두_담는다` 는 이 의존을 dev 의존의 예로 썼으므로, 같은 crate 의 남은 dev 의존 `uuid` 로 바꿨습니다.

## 3. rp-tauri-source

### 3.1 지운 단언과 native 앱의 검사

"남긴 검사" 는 공용 crate 소스에 대한 단언을 그대로 두고 이름만 바꾼 것입니다. 경로를 적지 않은 native 검사는 `native/taide-native-app/src` 의 앱 lib 검사입니다.

| 파일(`crates/taide-runtime/tests/`) | 남긴 검사 | 지운 단언이 지키던 규칙 | native 앱의 검사 |
| --- | --- | --- | --- |
| `agent_hook_server.rs` | `훅_서버_시작은_기존_서버_확인과_감독_작업과_종료_확인을_거쳐_store에_등록한다` | loopback 에만 bind, accept·connection 을 감독 작업으로 띄움, 같은 store 로 시작·정지 | `native_agent_hooks는_실제_loopback_인증_상태_이벤트와_stop_재시작을_보존한다` |
| `agent_hook_payload.rs` | 없음(검사 삭제) | 인증 뒤에만 payload 를 적용, 403·400·200 응답 | 같은 검사(토큰 없음·틀림·잘못된 경로 403 뒤 상태와 이벤트 불변, 깨진 JSON 400, 200) |
| `agent_hook_reconcile.rs` | 없음(검사 삭제) | 설정 변경·재조정·제거가 공용 action 을 쓰고 서버 시작은 필요할 때만 | `native_agent_hooks_toggle은_합성_home의_설치된_hook만_갱신하고_실제_서버를_끈다` |
| `agent_hook_action_owner.rs` | `훅_status_install_uninstall은_각자_감독_작업을_등록한다` | 세 action 에 같은 감독자를 넘김 | `실제_hooks는_토글_뒤_임시_프로젝트와_가짜_home에_설치_해제하고_원본_오류를_알린다` |
| `agent_probe.rs` | `agent_host는_모든_probe를_감독되는_agent_probe로_실행하고_emitter는_필요할_때_한번_조회한다` | pid 조회와 `claude --version` 조회를 감독자로 실행 | `agent_poll은_foreground_pid와_probe로_상태를_발행하고_재등록없이_종료에서_회수한다`, 위 toggle 검사 |
| `agent_poll.rs` | `poll_agents는_agent_poll_감독_작업으로_등록한다` | 감독 작업 하나로 주기 조회를 띄우고 공용 `poll_agents` 에 위임 | `agent_poll은_foreground_pid와_probe로_상태를_발행하고_재등록없이_종료에서_회수한다` |
| `layout_window_actions.rs` | `탭_창_이동은_창_생성_뒤_탭을_옮기고_빈_창을_정리한_다음_layout을_교체한다` | 창 열기·닫기는 앱이 맡고 이동 규칙은 공용 action 이 맡음, 창 닫힘이 탭 복귀를 띄움 | `실제_app_탭_메뉴는_탭을_새창_기존창_메인창으로_옮기고_보조창_탐색기로_reveal_rename한다`, `실제_app_보조_창_닫기의_탭_복귀는_host_제출이_실패하면_다시_보낸다`, `실제_app_보조_창은_viewport로_복원되어_자기_셸과_키맵과_닫힘을_따른다` |
| `project_build.rs` | 없음(검사 삭제) | attach·restore 의 무거운 준비를 감독자로 실행하고 guard 는 그 뒤에 잡음 | `hooks_enabled_프로젝트는_거절없이_열리고_guard밖_reconcile을_기다리지_않는다`, `hooks_off_생산용_factory는_서버없이_restore하고_종료후_새_attach를_거절한다`, `tests/projects.rs::실제_project_open_restore_file_tab_전체_tree와_exit가_같은_소유권을_쓴다` |
| `periodic_layout_flush.rs` | 없음(검사 삭제) | 감독 작업 `layout-flush` 가 2초마다 바뀐 레이아웃을 저장 | **없음. 제품에도 없음(3.2절)** |
| `task_supervisor_blocking.rs` | 없음(검사 삭제) | 최근 목록·언어 변경에 메뉴를 다시 그리고, 같은 값이면 그리지 않음 | `연결된_메뉴바는_최근_목록을_그리고_변경에_다시_그리며_클릭을_넘긴다`, `최근_목록_변경_이벤트만_다시_읽기를_요청하고_초안_보존_수를_한번씩_넘긴다` |

같은 파일의 동작 검사는 모두 남겼습니다. `agent_probe.rs` 의 이 검사는 `81e96198` 부터 실패한다고 `02-stack-and-environment.md` 에 적혀 있던 것이고, Tauri 쪽 단언을 지운 지금은 통과합니다.

### 3.2 찾은 문제: native 앱에 주기 레이아웃 저장이 없음

- v0.3.0: `src-tauri/src/lib.rs` 가 감독 작업 `layout-flush` 로 `taide_runtime::layout_actions::flush_layouts_periodically` 를 `LAYOUT_FLUSH_INTERVAL_MS`(2,000ms) 간격으로 돌립니다. 탭·분할·크기 변경이 2초 안에 디스크에 남습니다.
- native: `flush_layouts_periodically` 를 부르는 곳이 없습니다. `save_layout` 은 `native/taide-native-app/src/host.rs` 의 `flush_layouts` 한 곳에서만 부르고, 그 호출은 정상 종료(`application.rs`), 프로젝트 닫기 명령(`domains/shell.rs`), 프로젝트 수명주기 port 의 `await_project_flush`(`projects.rs`) 셋뿐입니다.
- 영향: native 앱이 비정상 종료되거나 강제 종료되면 마지막 정상 저장 뒤의 레이아웃 변경(열린 탭, 분할, 보조 창, 편집기 위치)을 잃습니다. 문서 내용의 mirror 는 별도 경로라 이 문제와 무관합니다. 소스로 확인한 것이고 앱을 켜서 재현하지는 않았습니다.
- 이 lane 은 제품 동작을 바꾸지 않으므로 고치지 않았습니다. `flush_layouts_periodically` 는 지금 검사만 쓰지만 고칠 때 필요하므로 다음 묶음에서 "쓰는 곳 없음" 으로 지우면 안 됩니다.

### 3.3 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행 시점 |
| --- | --- | --- | --- | --- |
| 주기 레이아웃 저장 | 탭을 연 뒤 앱을 강제 종료하고 다시 켬 | 제품에 기능이 없음(3.2절) | 비정상 종료 때 레이아웃 유실 | 기능을 넣을 때 실제 App 검사로 함께 추가 |
| 훅 서버의 인증 순서 | 틀린 토큰과 깨진 JSON 을 함께 보냄 | 지금 검사는 틀린 토큰에 정상 본문만 보냄. 코드는 `constant_time_eq` 뒤에 본문을 읽음 | 순서가 바뀌면 인증 없는 요청이 400 을 받아 본문 해석 여부가 드러남 | `agent-hooks.rs` 의 `handle_connection` 을 고칠 때 |
| watcher 복원 이벤트의 순서 | 시작 때 프로젝트 여러 개를 복원하는 중에 변경 요청이 들어옴 | 원본은 guard 를 놓은 뒤 이벤트를 보내고, native `restore_watchers` 는 guard 를 쥔 채 `FsRescanRequired` 를 보냄. 발행이 큐에 넣는 동작이라 지금은 막히지 않음 | 이벤트 수신 쪽이 같은 guard 를 기다리게 바뀌면 교착 | `projects.rs` 의 `restore_watchers` 나 이벤트 sink 를 고칠 때 |

## 4. rp-snippet-oracle

| 검사 | fixture(`native/taide-native-ui/tests/fixtures/`) | 사례 수 |
| --- | --- | --- |
| `snippet-parser.rs::설치된_monaco의_실제_raw문법_ast와_escape_choice_변수_transform을_대조한다` | `snippet-parser-syntax-reference.json` | 34 |
| `snippet-parser.rs::snippet_normalization은_원본_기본값_참조_순환_choice_transform복제와_final_tabstop을_보존한다` | `snippet-parser-complete-reference.json` | 212 |
| `snippet-parser.rs::snippet_expansion은_원본_variable해석_문맥_ast_text_범위와_부모관계를_보존한다` | `snippet-parser-variables-reference.json` | 69 |
| `snippet-parser.rs::snippet_whitespace는_원본_삽입순서_들여쓰기와_eol_ast_범위를_보존한다` | `snippet-parser-whitespace-reference.json` | 90 |
| `snippet-parser.rs::snippet_variables는_실제_rope_선택과_원본_커서_문맥_clipboard분배를_보존한다` | `snippet-variable-context-reference.json` | 선택 216, 클립보드 14 |
| `snippet-session.rs::snippet_session은_원본_범위stickiness와_실제_편집_tab_choice_transform시점을_보존한다` | `snippet-session-reference.json` | 범위 1680, 세션 14 |

- Monaco 버전은 0.56.0 입니다(`node_modules/monaco-editor/package.json`). fixture 머리의 `source` 에도 적힙니다.
- 생성 명령: `bun /Users/woka/personal-repo/TAIDE-lanes/remove-tauri-code/docs/utils/2026-12-22-native-snippet-oracles/generate.mjs`. 같은 폴더의 원래 oracle 3개를 모드별로 실행해 fixture 6개를 씁니다. oracle 의 입력과 계산은 바꾸지 않았고 `node_modules` 경로만 절대경로로 바꿨습니다.
- 고정하기 전 비교: 같은 oracle 을 원래 위치에 두고 bun 으로 실행해 두 검사 파일이 10건·5건 통과했습니다. 이때 검사가 단언하는 사례 수(위 표의 값)는 고정한 뒤에도 같은 상수입니다.
- 고정한 뒤 비교: 두 검사 파일이 bun 실행 코드 없이 10건·5건 통과합니다. fixture 의 사례를 oracle 의 표준 출력과 비교해 여섯 개 모두 내용이 같음을 확인했습니다.
- 재확인(2026-12-22, 리뷰 반영): 위 생성 명령을 다시 실행해 fixture 6개가 실행 전 파일과 바이트까지 같음을 확인했습니다. 사례 수도 위 표와 같습니다.
- 경로 제약: 이 폴더의 oracle 3개와 `generate.mjs` 는 lane 규칙(원본은 메인 작업 트리의 `node_modules` 를 절대경로로 읽음)에 따라 `/Users/woka/personal-repo/TAIDE/node_modules` 를 씁니다. 저장소 루트 기준 상대 경로를 쓰는 4.1절의 편집기 oracle 과 다릅니다. 그 폴더를 지우거나 기기를 바꾸면 `monaco-editor` 0.56.0 을 설치하고 네 파일의 경로를 고쳐야 다시 생성할 수 있습니다. 검사는 fixture 만 읽으므로 영향을 받지 않습니다.
- `TAIDE_M8_ORACLE_BUN` 환경 변수와 `Command` 로 bun 을 실행하는 코드를 없앴습니다. 남은 이름은 이전 QA 문서의 기록뿐입니다.

### 4.1 편집기 crate 의 oracle 스크립트 이동

완료 조건의 `rg` 는 `native/taide-native-editor/tests/fixtures` 의 생성 스크립트도 찾습니다. Rust 검사는 이 `.mjs` 를 실행하거나 읽지 않고 생성된 `.rs` 만 읽으므로, 메인 채택 결정 4번(생성 스크립트는 `docs/utils` 에 남김)에 맞춰 58개를 모두 `docs/utils/2026-12-22-native-editor-oracles/` 로 옮겼습니다.

- 서로 import 하는 도우미가 섞여 있어 `node_modules` 를 직접 읽지 않는 파일도 함께 옮겼습니다.
- 바꾼 것은 경로뿐입니다: `node_modules` 는 저장소 루트 기준 상대 경로로, 결과를 쓰는 곳은 `native/taide-native-editor` 의 원래 위치로 바꿨습니다. 이전 기기의 절대경로로 `node_modules` 를 읽던 스크립트도 같은 상대 경로로 맞췄습니다.
- 바꾼 경로가 가리키는 파일이 모두 있음을 확인했습니다. 스크립트는 실행하지 않았습니다. 실행하면 fixture 와 `src` 의 생성 파일을 덮어쓰기 때문입니다. 다시 실행하려면 저장소 루트에 `monaco-editor` 0.56.0 과 `emmet-monaco-es` 5.7.0 이 든 `node_modules` 가 필요합니다.
- 기능표 `editor-emmet`·`editor-builtin-language-services` 행의 근거 링크를 새 경로로 고쳤습니다(판정 불변). 그 밖의 이전 QA 와 `11-remaining-editor-preview.md` 의 `EDT/fixtures/*.mjs` 는 당시 기록이라 고치지 않았습니다.

## 5. 검증

cargo 는 모두 `--locked --offline --target-dir /Users/woka/personal-repo/TAIDE-lanes/targets/remove-tauri-code` 로 실행했습니다.

| 명령 | 결과 |
| --- | --- |
| `rg -n "(\.\./){2,}(src\|src-tauri\|node_modules\|e2e)/" native crates` | 0건 |
| `cargo fmt --all --manifest-path Cargo.toml -- --check` | 통과 |
| `cargo clippy --workspace --all-targets -- -D warnings` | 통과 |
| `cargo test --workspace --no-fail-fast -- --skip …`(휴지통 이름 4개) | 2294 통과, 실패 0 |
| `cargo fmt --manifest-path native/taide-native-ui/Cargo.toml -- --check` | 통과 |
| UI `cargo clippy --all-targets --features native-host,inspection -- -D warnings` | 통과 |
| UI `cargo test --no-fail-fast --features native-host,inspection`(필터 없음) | 1275 통과, 실패 0 |
| UI `cargo test --test snippet-parser --test snippet-session`(고정하기 전, bun) | 15 통과 |
| UI 같은 명령(고정한 뒤, 옮긴 oracle 을 비운 상태) | 15 통과 |
| 앱 `cargo test --lib -- --test-threads=2 …`(3.1절의 앱 lib 검사 이름) | 11 통과, 실패 0 |
| 앱 `cargo test --test projects -- --test-threads=2 실제_project_open_restore_…` | 1 통과 |

- 앞 묶음에서 컴파일되지 않던 11개 target 이 이제 모두 컴파일되고 통과합니다.
- 첫 workspace 실행은 `metadata_수집은…` 1건이 실패했습니다. 원인은 2.4절의 `regex` 제거이고, 고친 뒤 위 결과를 얻었습니다.
- 루트 `Cargo.lock`: 기준 커밋과 비교해 패키지 649개에서 321개로 줄었고, 추가된 패키지 0, 버전 변경 0 입니다. 이 묶음이 바꾼 것은 `taide-theme` 의 의존 목록에서 `regex` 한 줄을 뺀 것입니다. native lock 은 바뀌지 않았습니다.
- 휴지통 이름 4개는 지시대로 제외했고 실행하지 않았습니다. 필터 없는 앱 전체 검사는 실행하지 않았습니다.

## 6. 남은 범위

- 3.2절의 주기 레이아웃 저장(메인이 처리할 lane 을 정해야 함).
- 원본의 TS 검사 `bundled-theme-licenses.test.ts` 는 번들 테마마다 `THIRD_PARTY_LICENSES.md` 에 고지가 있는지 봤습니다. Rust 에는 같은 검사가 없습니다. 테마를 더하거나 고지 문서를 고칠 때 직접 확인해야 합니다.
- 삭제 요청(빈 파일, 메인이 `git rm`):
    - `native/taide-native-ui/tests/fixtures/` 의 `snippet-parser-oracle.mjs`, `snippet-session-oracle.mjs`, `snippet-variable-context-oracle.mjs`
    - `native/taide-native-editor/tests/fixtures/*.mjs` 58개 전부(옮긴 파일 이름은 `docs/utils/2026-12-22-native-editor-oracles/` 와 같음)
