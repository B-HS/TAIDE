# commands-ui lane 묶음 settings-controls 검증 기록

> 작성일: 2026-11-09 · lane: commands-ui(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/commands-ui`, 브랜치 `lane/commands-ui`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/commands-ui`)
> 근거: `docs/handoff/native-completion/16-remaining-commands-ui.md` 2.5·2.6절, 3.3절(묶음 4), 3.4절(묶음 5), 3.6절 86 / 사양 `docs/research/2026-10-28-lane-commands-ui-spec.md` / 결정 `06-decisions.md` 6.7(결정 6 A 공용 위젯 완료 기준, 결정 7 A Body 13px)
> 같은 worktree의 앞 묶음(evidence-git) 미커밋 변경(`command-dispatch.rs` 키맵 41개 검사, `application-commands-tests.rs` git 검사, 기능표·16 문서)은 그대로 두고 이어서 작업했습니다.

## 1. 대상 ID와 판정

| ID | 판정 | 요약 |
| --- | --- | --- |
| commands-ui-30 `sync.uploadNow` | complete | 팔레트·키 → `Run::Sync(Upload)` → commands host 명령 → toast |
| commands-ui-31 `sync.downloadNow` | complete | 충돌 경고 toast의 "Pull Remote" → 강제 다운로드 |
| commands-ui-85 toast | complete | 마지막 action 소비자(동기화 충돌) 연결 + 4종×설명×동작 16조합 검사 |
| commands-ui-86 테마 토큰 | complete | `UI/ui-tokens.rs`(이 묶음) + Body 13px(global 묶음에서 완료). 메인 병합 조건은 8.1절 |
| commands-ui-79 switch | complete | `UI/ui-switch.rs`, settings 스위치 전부 이전 |
| commands-ui-76 progress | complete | `UI/ui-progress.rs`, LSP 설치 진행 이전 |
| commands-ui-70 checkbox | complete | `UI/ui-checkbox.rs`, VSIX 후보·검색 결과 그룹 이전 |
| commands-ui-69 card | partial | `UI/ui-card.rs`, Settings·Welcome 카드 이전. 남은 것: Welcome 카드 안쪽 대조 |
| commands-ui-84 file-group-header | partial | checkbox만 이전. 공용 머리 미착수 |
| commands-ui-68 button | partial | 토큰·focus-visible만 준비. 모듈·이전 미착수 |
| commands-ui-77 overlay scrollbar | partial | 미착수(토큰만) |

## 2. 원본 동작 근거

- 30·31: `src/entities/sync/sync.commands.ts` 7~43(`runSyncUpload` success/error, `runSyncDownload(force)` conflict → `toast.warning(title, {description, action: {label, onClick: runSyncDownload(true)}})`, 그 밖 success, 예외 error, 등록 41~42 활성 조건 없음). locale 키 9개는 `crates/taide-locale/resources/locales/*.json`의 원본 키를 그대로 사용.
- 85: sonner `toast.success/error/warning/info(title, {description?, action?})`, action 소비자는 동기화 충돌과 탐색기 재시도 둘(16 문서 3.3절 85 (b)).
- 86: `src/shared/styles/global.css` 138~155 shadcn 별칭(`--background`…`--ring`, `--radius` 0.375rem).
- 79: `src/shared/ui/switch.tsx` 6~21(h-[1.15rem] w-8, border transparent, checked `bg-primary`/unchecked `bg-input`, thumb `size-4 bg-background`, `translate-x-[calc(100%-2px)]`, `transition-transform`, focus-visible `border-ring ring-ring/50 ring-[3px]`, disabled `opacity-50`), 소비 구조 `src/features/settings/switch-field.tsx`(`<label>`가 라벨과 Switch를 감쌈).
- 76: `src/shared/ui/progress.tsx`(트랙 `bg-primary/20 h-1.5 rounded-full`, 표시줄 `bg-primary translateX(-(100-value)%)`), 소비 `src/features/settings/lsp-server-status-list.tsx` 54(`value = received/total*100`, `className='h-1'`).
- 70: `src/shared/ui/checkbox.tsx` 7~21(`size-3.5 rounded-xs border border-input`, checked `bg-primary border-primary text-primary-foreground`, `CheckIcon size-3`, disabled 50%, focus-visible 3px), 소비 `src/shared/ui/file-group-header.tsx` 21, `src/widgets/plugin-manager/vsix-import-dialog.tsx` 135~139(aria-label 없음).
- 69: `src/shared/ui/card.tsx`(`bg-card rounded-lg border py-* shadow-sm`, header·content `px-*`), Settings 카드 20px, Welcome 카드 16px(16 문서 3.4절 69 (b)).

## 3. 구현

### 3.1 묶음 4 (30·31·85)

- `UI/command-registry.rs`: `Run::Sync(SyncRun)`·`enum SyncRun { Upload, Download }`(둘 다 `#[cfg(feature = "native-host")]`), `execution()`에 `sync.uploadNow`·`sync.downloadNow`. 활성 조건 `Always` 그대로.
- `UI/intents/commands.rs`: `Intent::SyncUpload`, `Intent::SyncDownload { force }`(native-host).
- `APP/shell_keymap.rs` 첫 match(프로젝트 불필요)에 두 arm.
- `APP/domains/commands.rs`: `Command::SyncUpload(Arc<Ports>)`·`SyncDownload { force, ports }`, `Reply::SyncUploaded`·`SyncDownloaded`, `dispatch`는 `spawn_sync`(transient task `native-commands-sync`, 거절 시 `host::stopped()` 응답)로 host worker를 막지 않음, `apply_commands_reply`가 원본 toast 4종, `submit_sync_upload`·`pub(crate) submit_sync_download`(제출 실패도 실패 toast).
- `APP/toast.rs` `Action::SyncPullRemote`, `APP/application.rs` `run_toast_actions`에 arm 1개(공용 파일 match arm 추가만).
- `APP/domains/settings.rs`(settings 영역, 최소 수정): 업로드 arm 본문을 `pub(crate) async fn upload_sync`로 꺼내고 arm은 그것을 호출, `download_sync`를 `pub(crate)`로. 동작 불변(기존 `settings_sync_remote_tests` 통과).

### 3.2 묶음 5 (86 토큰, 79·76·70·69)

- `UI/ui-tokens.rs`: `Tokens`(background·foreground·card·popover·popover_border·primary·primary_foreground·muted·muted_foreground·accent·accent_foreground·destructive·border·input·ring·scrollbar 3·shadow), `new(theme)`, `from_visuals`(저장 전 근사, 패닉 없음), `store`/`get`/`resolve`, `focus_halo`, `enabled_color`, 상수(`RADIUS_XS/SM/MD/LG`, `BORDER_WIDTH`, `FOCUS_RING_WIDTH` 3, `FOCUS_RING_OPACITY` 0.5, `DISABLED_OPACITY` 0.5, `TRANSITION_SECONDS` 0.15 = Tailwind `--default-transition-duration`).
- 앱 연결: `APP/presentation-refresh.rs` `Appearances.tokens`(new에서 생성), `APP/application.rs` 시작 `apply_visuals` 다음 줄과 `APP/domains/settings.rs` `apply_presentation_appearances`에서 `tokens.store(context)`.
- `UI/ui-focus.rs`: CSS `:focus-visible` 판정(`is_visible`)과 ring 그림(`paint_ring`). 규칙은 `UI/snippet-editor.rs` `FocusModality`와 같음(키 입력·접근성 focus 요청은 키보드, 포인터 누름은 포인터). 68 이전 때 snippet-editor 쪽 판정을 이 모듈로 대체할 예정.
- `UI/ui-switch.rs` `paint`·`describe` → `UI/settings-view.rs` `switch_lines`가 사용(개별 트랙·thumb 그림, Checkbox 역할, 1px focus 테두리 삭제, `SWITCH_THUMB`·`SWITCH_INSET`·`DISABLED_OPACITY`·`Appearance.input` 삭제).
- `UI/ui-progress.rs` `show` → `UI/settings-sections-view.rs` `progress_line`(`PROGRESS_TRACK_OPACITY` 삭제).
- `UI/ui-checkbox.rs` `show`·`paint`·`describe` → VSIX 후보(`settings-sections-view.rs` 지역 `checkbox` 함수와 `CHECKBOX_SIZE/RADIUS` 삭제), 검색 결과 그룹(`APP/search-results.rs`, SVG check·`CHECK_ICON_SIZE`·`CHECKBOX_RADIUS`·`BORDER_WIDTH`·`PaintIcon<Icon>` bound 삭제, `APP/search-panel.rs` `checkbox_*` 색 3개 삭제).
- `UI/ui-card.rs` `show` → Settings section 카드(`settings-view.rs`, `CARD_RADIUS`·`Appearance.card` 삭제), Welcome 단축키 카드(`UI/shell.rs`, `Frame::group` → `ui_card::show`, `WELCOME_CARD_PADDING` 16).
- `UI/lib.rs` 모듈 목록 끝에 `ui_card`·`ui_checkbox`·`ui_focus`·`ui_progress`·`ui_switch`·`ui_tokens` 추가(알파벳 순, 기존 마지막 `tooltips` 뒤).

## 4. 원본과 다르게 둔 점(근거)

1. 31: 사양 (d) 5는 force 다운로드의 Conflict를 성공으로 보라고 했지만, 원본은 결과가 conflict면 force와 상관없이 경고 toast입니다(`sync.commands.ts` 27~33). 원본에 맞춰 `Reply::SyncDownloaded`에 force를 싣지 않았습니다. `force=true`는 충돌을 내지 않으므로(`sync_actions::decide_download_apply` 97) 실제 차이는 없습니다.
2. 30·31 toast 창: 원본은 명령을 실행한 창의 toaster. native 응답은 다음 프레임의 `ToastLayers` deref(그 프레임 OS focus 창)에 보입니다. 명령 직후 창을 바꾸지 않으면 같은 창입니다.
3. 79: 원본 thumb는 `transition-transform`만 있고 트랙 색은 `transition-all`로 함께 바뀝니다. native는 thumb 위치만 0.15초 전환하고 트랙 색은 즉시 바뀝니다. 접근성 노드는 원본 `<label>` 구조처럼 라벨 행 전체(클릭 대상)이고 역할은 `Role::Switch`.
4. 76: Radix는 0..max 밖 값을 무효로 보고 표시줄을 비웁니다. native는 0..100으로 잘라 그립니다(받은 바이트가 전체보다 큰 경우 등, 원본 결함 비재현).
5. 70: VSIX checkbox가 16px/4px에서 원본 14px/2px로 바뀌었습니다. 검색 결과 checkbox 반경도 4px에서 2px.
6. 69: 사양 (d)의 `header`·`content` 두 클로저 대신 내용 클로저 하나(두 소비자 모두 카드 안 배치를 직접 함). `shadow-sm`(0 1px 3px 검정 10%)을 새로 그립니다(기존 native는 없음).

## 5. 범위 밖 파일 최소 수정과 사유

| 파일 | 소유 | 수정 | 사유 |
| --- | --- | --- | --- |
| `APP/domains/settings.rs` | settings | `upload_sync` 추출, `download_sync` `pub(crate)`, `tokens.store` 1줄 | 30·31 실행 재사용(16 문서 (d) 1), 토큰 저장 지점(2.5절) |
| `APP/application.rs` | 공용 | `run_toast_actions` arm 1개, `tokens.store` 1줄 | 31 toast 동작, 토큰 저장 지점 |
| `APP/presentation-refresh.rs` | 공용 | `Appearances.tokens` 필드와 생성, 검사 단언 1개 | 2.5절 설계 |
| `UI/settings-view.rs`, `UI/settings-sections-view.rs`, `UI/settings-code-view.rs`(변경 없음) | settings | 그리기 함수만 공용 모듈 호출로 교체, 쓰이지 않게 된 상수·필드 삭제 | 결정 6 A (b) |
| `APP/search-results.rs`, `APP/search-panel.rs` | explorer-search | checkbox 그림만 교체, 쓰이지 않게 된 상수·필드·bound 삭제 | 결정 6 A (b) |
| `UI/shell.rs` | shell | Welcome 카드 Frame 교체, 상수 1개 | 결정 6 A (b) |
| `APP/shell_keymap.rs` 검사 | commands | `명령행_override는_…` 표의 `sync.uploadNow` 기대값 `None` → `Some` | 실행 경로가 생겨 원래 의도("실행 경로 있는 명령만 소비")대로 바뀐 값. 거절 예시는 `window.reload`가 계속 담당 |
| `UI/command-registry.rs` 검사 | commands | `enabled_판정은_…`에 `sync.uploadNow` native-host 분기 | 같은 이유(native-host 아닐 때는 기존 Unavailable 단언 유지) |
| `APP/command-dispatch.rs` 검사 | commands | 거절 목록에서 `sync.uploadNow` 제거·`window.reload`로 대체, 무프로젝트 수락 목록에 두 id, intent 단언 추가 | 16 문서 (d) 7 |

## 6. 검증(실제 실행 명령과 결과)

모든 cargo는 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/commands-ui`.

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --features native-host,inspection --all-targets` | 통과(경고는 기존 `tests/workbench.rs` 1880 unused mut 1건) |
| 앱 `cargo check --quiet --all-targets` | 통과(경고는 기존 vendor wry·`editor-code-actions.rs`·`zen.rs`·`application-inlay-hints-tests.rs`) |
| UI `cargo test --quiet --features native-host,inspection --lib` | 240 passed |
| UI `--test workbench` | 46 passed |
| UI `--tests`(전체 통합 검사) | snippet-parser 전까지 통과, `snippet-parser` 5건 실패: oracle이 상대 경로 `../../../../node_modules/monaco-editor/...`를 찾는데 worktree에는 node_modules가 없음(환경 원인, 이번 변경과 무관). 그 뒤 대상 중 workbench는 따로 실행해 통과 |
| UI `--no-default-features --features inspection --lib -- command_registry::tests` | 컴파일 실패: 기존 `src/settings-sections-view-tests.rs`가 native-host 전용 `taide_runtime`을 씀(이번 변경과 무관, 기존 상태). non-native-host 분기는 remote-web Wasm check로 컴파일만 확인 |
| 앱 `--lib -- domains::commands::tests::실제_app_ --test-threads=2` | 14 passed(sync 4건 포함, 키 override 포함) |
| 앱 `--lib -- command_dispatch::tests shell_keymap settings_sync_remote_tests toast --test-threads=2` | 48 passed, 1 failed(`shell_keymap::tests::명령행_override는_…`, 기대값 갱신 뒤 단독 재실행 1 passed) |
| 앱 `--lib -- keymap --test-threads=2` | 31 passed |
| 앱 `--lib -- search_results search_panel presentation_refresh domains::commands::tests settings_view_tests --test-threads=2` | 102 passed, 1 failed(`실제_app_첫_프레임은_…`: 미리보기 테마 적용 조건을 잘못 줘 10초 초과. `resolved_theme`도 함께 바꾸도록 검사 수정 뒤 단독 재실행 1 passed) |
| 앱 `--lib -- settings_ welcome --test-threads=2` | 54 passed |
| 앱 `--lib -- domains::commands::tests::실제_app_settings --test-threads=2` | 1 passed |
| remote-web `cargo check --quiet --target wasm32-unknown-unknown --lib` | 통과(경고는 기존 `browser-editor.rs`·`browser-application.rs`) |
| 앱 `cargo fmt -- --check` | 통과(내 파일 두 개만 `cargo fmt`로 정리) |
| UI `cargo fmt -- --check` | 내 파일은 통과. 남은 차이는 기존 `src/diff-view.rs`·`tests/diff-view.rs`(커밋된 상태, 이번 변경 아님)라 crate 전체 `cargo fmt`를 돌리지 않고 내 파일만 Edit로 맞춤 |
| `git status` | Cargo.toml·Cargo.lock 변경 없음 |

새 검사:

- UI: `command_registry::tests::sync_두_명령은_native_host에서만_실행경로를_갖고_항상_활성이다`, `toast::tests::일반_toast는_네_종류와_설명_액션_유무_16조합을_보존하고_액션이_있을때만_버튼을_그린다`, `ui_tokens::tests` 3건, `ui_switch::tests` 4건, `ui_progress::tests` 1건, `ui_checkbox::tests` 3건, `ui_card::tests` 1건.
- 앱: `domains::commands::tests::실제_app_팔레트_sync_업로드는_settings_탭_없이_성공과_실패를_원본_toast로_알린다`, `실제_app_팔레트_sync_다운로드_충돌은_경고_toast의_원격_당김으로_한번_강제_다운로드한다`, `실제_app_팔레트_sync_다운로드는_충돌이_없으면_바로_성공하고_미연결이면_실패를_알린다`, `실제_app_sync_업로드_키_override는_팔레트와_같은_성공_toast를_보인다`, `실제_app_settings_탭은_공용_switch_역할과_card_토큰으로_그린다`, 기존 `실제_app_첫_프레임은_…`에 토큰 시작 저장·미리보기 재저장 단언, 기존 `presentation_refresh::tests::native_presentation_refresh는_…`에 번들 테마 전부 `tokens` 단언.
- 가짜 포트: 메모리 `SecretStore`(`MemorySecrets`), 가짜 `GistClient`(`SyncGist`, 업로드·조회 횟수). 실제 GitHub·Keychain·네트워크 없음.

## 7. 남은 범위

- 86: 결정 7 A Body 13px는 global 묶음에서 완료(`2026-11-09-native-lane-commands-ui-global.md` 3.2절). menu·modal·선택 행 토큰도 묶음 6에서 `Tokens`에 추가됨. 남은 것은 메인 병합 때 창별 테마 교체에 토큰을 넣는 일(8.1절).
- 69: Welcome 카드 안쪽(CardTitle 12px + lucide keyboard 아이콘 gap 6, CardContent 2열 grid gap 16/6, 12px) 원본 대조와 workbench Welcome 카드 여백 단언.
- 84: `APP/file-group-header.rs` 공용 머리와 문제 패널·검색 결과 이전. 두 패널의 활성화(`inputs.activate(.., SpaceActivation::Press)` 대 `activated`)와 글자 배치(`paint_tail`/`paint_label` 대 `paint_line`) 경로가 달라 합칠 때 회귀 검사 범위가 큼.
- 68: `UI/ui-button.rs`와 46개 TS 소비 화면에 대응하는 native 화면 이전, snippet-editor focus 판정의 `ui_focus` 대체, close-dirty-tab 채움색 App 검사.
- 77: `UI/ui-scroll.rs`(metrics 이식, overlay track·thumb·자동 숨김·drag·track 클릭)와 소비 화면 이전 전부.
- 실기(배치 31): focus 링 픽셀, 실제 gist·Keychain(허락 P04·P11).

## 8. 수정(commands-ui lane 리뷰 반영, 2026-11-09)

### 8.1 차단: 메인 517af518의 창별 테마 교체와 `Appearances.tokens` (86·67·79·70·76)

확인한 사실(실제 코드, `git show 517af518:…`와 lane 작업 트리 대조)

- lane 기준 커밋은 8df2a5e2이고, 메인 517af518(misc lane 병합, 기능 커밋 c32ef946)은 `APP/domains/settings.rs`의 `apply_presentation_appearances`를 `swap_presentation_appearances(&mut self, context, appearances) -> Appearances`로 바꿨습니다. 이 함수는 모든 필드를 `std::mem::replace`로 교체하고 이전 값으로 `Appearances { visuals, shell: …, …, toast: … }` literal(`..` 없음)을 만들어 돌려줍니다. 보조 창 pass 앞뒤 `begin_window_appearances`·`finish_window_appearances`(메인 `domains/shell.rs` 1536·1571)가 이 함수를 불러 그 창의 theme preview를 넣었다가 메인 창 값을 되돌립니다. 팔레트·키바인딩 편집기는 메인에서 새로 생긴 `swap_appearance`로 교체됩니다.
- lane은 `Appearances`에 `tokens`를 더했고(`APP/presentation-refresh.rs` 217) lane의 `apply_presentation_appearances`에 `appearances.tokens.store(context);` 1줄을 더했습니다(lane `APP/domains/settings.rs` 1272). 공용 토큰은 egui `Context` temp data 한 칸이라 창 구분이 없습니다(`UI/ui-tokens.rs` `store`).
- 리뷰가 적은 두 결과가 그대로 성립합니다. (1) 병합하면 메인 literal에 `tokens`가 없어 컴파일 실패하고, lane의 store 줄은 메인이 다시 쓴 함수 본문과 텍스트 충돌합니다. (2) 필드만 채워 컴파일시키고 저장 토큰을 교체하지 않으면, 보조 창 theme preview pass에서 `Tokens::resolve`를 읽는 공용 위젯(`ui_switch`·`ui_checkbox`·`ui_progress`·`ui_card`)과 `Tokens::resolve`를 넘기는 소비자(`ui_dialog::alert_retained`를 쓰는 `APP/close_dialog.rs`·`APP/delete_dialog.rs`·`APP/search-panel.rs`, `UI/theme-editor.rs`, `UI/project-group-dialog.rs`, `UI/project-display-dialog.rs`, `UI/theme-color-picker.rs`)가 메인 창 토큰으로 그려집니다. 같은 창의 팔레트(`command_palette::Appearance.tokens`)와 Settings Popover·Alert(`settings_view::Appearance.tokens`)는 창별로 교체된 토큰을 써서 한 창 안에서 색이 어긋납니다.
- 같은 base 위치 비교로 본 다른 공용 파일 변경(`APP/application.rs`, `UI/command-palette.rs`, `UI/keybinding-editor.rs`, `APP/domains/settings.rs`의 `ReportedFailures`·`unreported_failure` 부근)은 메인 hunk와 겹치지 않습니다. 실제 병합은 lane 규칙상 하지 않았으므로 이 판단은 diff 위치 비교입니다.

lane에서 고치지 못하는 이유와 준비한 것

- `swap_presentation_appearances`와 보조 창 미리보기 경로는 lane 기준 커밋에 없고, 메인을 병합하는 git 작업은 lane 규칙상 금지입니다. 그래서 결함 재현 검사(보조 창 pass 중 공용 위젯 색)는 lane에서 쓸 수 없고, 해결은 병합 때 메인이 적용합니다.
- 병합에 쓸 API는 이미 있습니다: `UI/ui-tokens.rs` `Tokens::swap(self, ctx) -> Tokens`(새 토큰 저장, 이전 토큰 반환, 저장 전이면 현재 visuals 근사 반환). 리뷰 제안(`Tokens::get`으로 이전 값, `store`로 새 값, `None`이면 `from_visuals`)과 같은 동작입니다.
- 계약 검사: 기존 `ui_tokens::tests::swap은_새_토큰을_저장하고_이전에_쓰던_토큰을_돌려주며_되돌리면_원래_토큰이다`, `ui_progress::tests::창이_바꿔_넣은_토큰으로_그리고_되돌리면_공유_토큰으로_그린다`(교체 중 막대 색 = 창 토큰, 되돌린 뒤 = 공유 토큰)에 더해, 이번에 `ui_tokens::tests::저장_전_swap을_visuals_교체_앞에서_부르면_돌려받은_토큰이_교체_전_visuals_근사다`를 추가했습니다(아래 2의 호출 순서 계약).

병합 해결 절차(메인이 lane을 병합할 때)

1. `APP/domains/settings.rs` 충돌은 메인 `swap_presentation_appearances`를 택하고, lane의 `appearances.tokens.store(context);` 줄은 버립니다(같은 토큰을 두 번 저장하지 않게).
2. 메인 함수의 첫 부분을 아래처럼 바꾸고 literal에 `tokens`를 넣습니다. `swap`은 `apply_visuals`보다 먼저 불러야 저장 전 fallback이 바뀌기 전 visuals의 근사가 됩니다. 나머지 필드는 메인 그대로 둡니다.

    ```rust
    let visuals = context.global_style().visuals.clone();
    let tokens = appearances.tokens.swap(context);
    presentation::apply_visuals(context, &appearances.visuals);
    crate::presentation_refresh::Appearances {
        visuals,
        tokens,
        shell: replace(&mut self.shell.colors, appearances.shell),
    ```

3. `begin_window_appearances`·`finish_window_appearances`는 바꾸지 않습니다. 둘 다 `swap_presentation_appearances`를 거치므로 토큰도 같이 들어갔다 돌아옵니다. `finish`가 캐시하는 창 `Appearances`에도 창 토큰이 남습니다.
4. `APP/application.rs` 시작 지점의 `presentation::apply_text_styles(&egui);`·`appearances.tokens.store(&egui);`(lane 396~397)는 메인이 바꾸지 않은 구간이라 그대로 둡니다.

병합 게이트(메인)

1. 앱 `cargo check --quiet --all-targets`.
2. 앱 lib `-- 실제_app_보조_창_theme_preview는 실제_app_첫_프레임은 실제_app_settings_탭은 --test-threads=2`. `실제_app_첫_프레임은_…`은 메인 창 미리보기 뒤 `Tokens::get == Some(Tokens::new(previewed))`를 단언하므로, 병합 뒤 `swap_presentation_appearances`가 토큰을 저장하지 않으면 실패합니다.
3. 보조 창 토큰 단언 추가(메인 `application-auxiliary-window-tests.rs` `실제_app_보조_창_theme_preview는_…`의 "window preview" 단계 뒤): 창 pass가 끝난 뒤 `Tokens::get(&context) == Some(Tokens::new(&resolved).unwrap())`(메인 토큰 복원), 창 출력에 `fill == Tokens::new(&window_preview).card`·`stroke.color == .border`·`corner_radius == RADIUS_LG`인 rect(공용 card, `실제_app_settings_탭은_…`과 같은 판정)가 있고 resolved 토큰의 같은 조합 rect는 없음. 먼저 두 테마의 `panel.background`·`app.border`가 다른지 `assert_ne!`로 확인합니다.

판정

- lane 단독 상태(창별 미리보기 경로 없음)에서 86·67·79·70·76의 판정은 그대로 둡니다. 메인 병합 뒤에는 위 절차 1~2와 게이트 1~3이 끝나야 그 판정이 유지됩니다. 기능표 각 행 비고에 "메인 병합 조건"으로 적었습니다.

### 8.2 앞 묶음 서술 정정

- 1절 표의 86 행과 7절 86 항목이 이 묶음 당시 상태(partial, Body 13px 남음)로 남아 기능표·global QA(complete)와 달랐습니다. Body 13px은 global 묶음에서 끝났으므로 두 줄을 현재 상태로 고쳤습니다.

### 8.3 검증(실제 실행)

| 명령(요지, `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/commands-ui`) | 결과 |
| --- | --- |
| UI `cargo test --quiet --features native-host,inspection --lib -- ui_tokens ui_progress` | 7 passed(새 계약 검사 포함) |
| UI `cargo check --quiet --features native-host,inspection --all-targets` | 통과(경고는 기존 `tests/workbench.rs` 1880 `unused_mut`) |
| UI `cargo fmt -- --check` | 바꾼 `src/ui-tokens-tests.rs`는 차이 없음. 남은 차이는 기존 `src/diff-view.rs`·`tests/diff-view.rs`(6절과 같음) |
| remote-web `cargo check --quiet --target wasm32-unknown-unknown --lib` | 통과(경고는 기존 `browser-editor.rs`·`browser-application.rs`) |
| 앱 `cargo test --quiet --lib -- 실제_app_팔레트_git_revert_head 실제_app_window_reload 실제_app_첫_프레임은 --test-threads=2` | 3 passed |
