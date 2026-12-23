# fix-desktop-35 project: 레일·사라진 폴더·최근 항목·사이드바 보기

작성일 2026-12-23. lane `fix-desktop-35` 묶음 2/2. 전문은 `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-35-project.md` 입니다.

## 1. id 별 판정

| id | 판정 | 고친 곳 | 검사 |
| --- | --- | --- | --- |
| workspace-1 | fixed | `crates/taide-project/src/service.rs` `predates_window_chrome`(새 함수)·`promote_legacy_window_chrome`·`restore_session`, `crates/taide-runtime/src/project_actions.rs` `restore_state` | `project_boot_restore_runtime.rs` `접은_사이드바는_몇_번을_…`, `옛_세션의_zen은_한_번만_…`, `숨겨진_채_저장된_레일은_…`. crate `창의_zen은_활성_프로젝트의_…`. 앱 `실제_app_명령_b로_접은_사이드바는_…` |
| workspace-3 | partial | 앱 `missing_draft.rs` `draft_owner`(새 함수), `tabs.rs` `close`, `domains/editor.rs` `retry_unread_files`(새 함수, 2026-12-24 `domains/shell.rs` 에서 옮김), `domains/explorer_search.rs` 한 줄 | 앱 `실제_app_폴더가_사라진_프로젝트의_탭은_…`. 통합 `tests/missing_draft.rs` `폴더가_사라진_프로젝트의_초안은_…`·`열린_프로젝트_안에_있던_하위_프로젝트_…`, `tests/tabs.rs` `폴더가_사라진_프로젝트와_프로젝트_밖_경로의_…` |
| workspace-4 | fixed | UI `controller.rs` `generation`(새 함수), 앱 `welcome.rs` `tick` | `welcome-tests.rs` `welcome_최근목록은_snapshot_번호가_바뀔_때마다_…`, UI `tests/controller.rs`(번호 단언 추가). 앱 `실제_app_프로젝트를_열고_닫을_때마다_…` |
| gitChanges-1 | fixed | UI `symbol-sidebar.rs` `follow`(새 함수)·`reconcile`·`entry`·`take`·`view` | UI `보기는_슬롯별로_남아_…`, `검색_요청은_slot의_프로젝트가_바뀌면_…`(취소 경로 추가). 앱 `실제_app_프로젝트를_바꿔도_사이드바는_고른_보기로_남는다` |

앱 실제 App 검사 4개는 새 파일 `native/taide-native-app/src/application-project-state-tests.rs` 에 있습니다. 종료한 뒤 디스크에서 다시 켜는 일까지 실제 경로로 돌립니다.

workspace-3 은 finding 의 재현 순서(폴더가 없는 상태로 켬)를 모두 고쳤습니다. 앱을 켜 둔 채 폴더가 사라지는 경우 두 가지가 남아 partial 입니다(6절).

## 2. 정한 동작

- **레일(workspace-1)**: 세션 파일에 `windowChrome` 이 아예 없을 때만 옛 형식으로 보고 Zen 만 한 번 옮깁니다. 접은 사이드바는 옮기지도 지우지도 않습니다. 레일을 접는 화면은 어느 버전에도 없었으므로 옛 배치 파일의 `sidebarCollapsed` 는 언제나 탐색기 접힘이었습니다. 숨겨진 채 저장된 레일은 세션을 읽을 때 다시 보이게 합니다. 디스크의 값은 다음 세션 저장 때 바뀝니다. 저장 형식은 그대로입니다.
- **사라진 폴더(workspace-3)**: 초안은 앱 데이터 폴더에 있으므로, 초안이 어느 프로젝트 것인지 찾을 때만 사라진 폴더의 경로를 글자로 견줍니다. 파일을 읽고 쓰는 길은 전과 같이 `root_guard` 를 지나 사라진 폴더와 프로젝트 밖 경로를 거절합니다. 폴더 밖 이웃 경로와 `..` 로 나가는 경로가 여전히 거절되는 것을 검사로 고정했습니다.
- **탭 닫기**: 소유 프로젝트를 찾지 못해도 탭은 닫힙니다. 저장하지 않은 탭은 전처럼 묻고, "저장 안 함"을 골랐을 때 초안을 지웁니다. 재시작으로 승인이 없어진 CLI 파일 탭도 같은 이유로 닫히지 않던 것이 함께 고쳐졌습니다.
- **폴더가 돌아온 뒤**: "프로젝트 다시 열기"나 프로젝트를 닫았다 여는 일이 끝나면 실패로 기억하던 파일을 다시 읽습니다. 그래서 초안이 편집기에 저장 안 됨 상태로 이어집니다.
- **최근 항목(workspace-4)**: 셸 snapshot 에 번호를 붙이고 번호가 바뀌면 다시 읽습니다. 번호를 snapshot 안에 두면 다른 lane 의 검사까지 고쳐야 해서 발행하는 쪽에 두었습니다.
- **사이드바 보기(gitChanges-1)**: 원본의 보기 상태는 `explorer-container.tsx` 58 의 `useState` 이고 프로젝트가 바뀌어도 다시 만들어지지 않습니다. 검색 화면만 `explorer-panel.tsx` 의 `key={projectId}` 로 새로 만듭니다. 그대로 맞췄습니다. 보기는 프로젝트가 아니라 칸(slot)의 것이라, B 에서 검색으로 바꾸고 A 로 돌아오면 A 도 검색입니다.

## 3. 검사가 놓쳤던 이유와 고친 기대값

- workspace-1: 부팅 검사가 결함을 정상으로 단언했고, ⌘B 로 접은 뒤 다시 켜는 검사가 없었습니다.
- workspace-3: 초안 검사는 파일만 지우고 폴더는 남겼습니다. 닫기 검사에도 폴더가 없는 경우가 없었습니다.
- workspace-4: 검사가 같은 snapshot 을 계속 쥐고 있어 주소가 다시 쓰일 일이 없었습니다.
- gitChanges-1: UI 검사가 보기가 `Files` 로 돌아가는 것을 기대값으로 두었습니다.

| 검사 | 전 | 후 | 근거 |
| --- | --- | --- | --- |
| `project_boot_restore_runtime.rs` `legacy_chrome은_…` → `옛_세션의_zen은_…` | 접은 사이드바가 레일 숨김으로 바뀌고 배치에서 지워짐 | 레일은 보이고 접은 사이드바는 배치에 남음. 세션 파일에서 `windowChrome` 을 뺀 진짜 옛 형식으로 검사 | 메인 결정 |
| `service.rs` `창_크롬은_활성_…` → `창의_zen은_활성_…` | 접은 사이드바도 비움 | Zen 만 비움 | 같음 |
| `native_data_compat.rs` `native가_쓴_…` | 레일 숨김 `true` 를 그대로 읽음 | 왕복 값을 Zen `true` 로 바꿈 | 숨긴 레일은 이제 그대로 읽지 않음 |
| `application-window-state-tests.rs` `실제_app_재시작은_…` | 재시작 뒤 레일 숨김 | 재시작 뒤 레일 보임 | 같음 |
| `symbol-sidebar-tests.rs` `outline_진입은_…` → `보기는_슬롯별로_…` | 프로젝트가 바뀌면 `Files` | 고른 보기 유지 | 원본 동작 |

`Views::view` 는 프로젝트 인자가 필요 없어져 뺐고, 부르는 검사 세 파일은 인자만 고쳤습니다.

## 4. 원본과 다르게 둔 점

- workspace-1, workspace-3: 원본 v0.3.0 에도 같은 공용 코드가 있습니다. 레일을 되살릴 방법이 없고 초안을 볼 수 없으므로 재현하지 않습니다(메인 결정).
- 사라진 폴더의 초안을 "저장 안 함"으로 닫으면 초안을 바로 지웁니다. 원본은 다음 부팅 정리 때까지 남깁니다. 버린 내용이 다시 나타나지 않게 한 것이고, 파일만 지워진 경우의 기존 native 동작과 같습니다.

## 5. 실패 → 통과

고치기 전 코드에서 확인한 실패:

- taide-runtime 부팅 검사 3개: 레일 숨김 `true`.
- 앱 `실제_app_명령_b로_…`: 첫 재시작에서 사이드바가 펼쳐지고 레일이 없음. `실제_app_폴더가_사라진_…`: 고치지 않은 탭이 닫히지 않음. `실제_app_프로젝트를_바꿔도_…`: `Outline` 대신 `Explorer`.
- 통합 `missing_draft` 2개와 `tabs` 1개: `error.path.outsideOpenProjects`, 하위 프로젝트는 초안 없음.
- UI `symbol_sidebar` 2개: `Files` 로 돌아감.
- `welcome`: 옛 snapshot 을 놓은 뒤 같은 주소에 새 snapshot 이 놓일 때까지 할당한 검사가 "다시 읽지 않음"으로 실패했습니다. 점검자가 코드로만 짐작한 원인이 맞습니다. 고친 뒤에는 주소를 쓰지 않아 번호 검사로 바꿨습니다.
- 앱 `실제_app_프로젝트를_열고_닫을_때마다_…` 는 고치기 전에도 통과했습니다. 뒤따르는 다른 이벤트가 목록을 다시 읽게 해서입니다. 회귀 방지용입니다.

마지막 결과(모두 `--locked --offline`, lane 전용 target):

| 명령 | 결과 |
| --- | --- |
| `cargo test` taide-project | 100 통과 |
| `cargo test` taide-runtime | 522 통과 |
| `cargo test` taide-model | 전부 통과 |
| UI `cargo test --features native-host,inspection`(필터 없음) | 전부 통과 |
| 앱 `--lib -- project rail welcome tab draft sidebar string_audit --test-threads=2`, 휴지통 검사 제외 | 128 통과 |
| 앱 `--lib` 검색·탐색기·단축키·명령·Git 바탕·보조 창·Zen·종료·닫기·시작 등 이웃 검사 | 210 통과 |
| 앱 `--test tabs --test missing_draft --test projects` | 3, 7, 7 통과 |
| UI `cargo check --all-targets --features native-host,inspection`, 앱 `cargo check --all-targets`(기본과 `inspection`) | 종료 코드 0 |
| `cargo clippy --all-targets -- -D warnings` taide-project·taide-runtime·taide-model·UI·앱(기본과 `inspection`) | 종료 코드 0 |
| `cargo fmt -- --check` 같은 crate 5개 | 종료 코드 0 |

UI 전체 검사는 처음에 `tests/controller.rs` 1개가 실패했습니다. 한 명령이 snapshot 을 두 번 발행할 수 있는데 번호를 정확한 값으로 단언했기 때문입니다. 늘어나는지만 보게 고치고 전체를 다시 돌렸습니다.

## 6. 드라이버 확인

시나리오는 `parity/lanes/fix-desktop-35/scenarios/`, 화면은 `shots/` 의 같은 이름입니다. 폴더 이름은 앱 안 터미널에서 바꿨습니다.

| 시나리오 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| `before-cmdb`·`-r1`, `after-cmdb`·`-r1`~`-r3` | 재시작하면 레일이 없고 사이드바가 펼쳐짐 | 세 번 다시 켜도 레일이 보이고 사이드바는 접힘. `session.json` 의 레일 숨김을 `true` 로 고쳐 켜도 레일이 보임 |
| `before-gone`·`-r1`, `after-gone`·`-r1`~`-r4` | ⌘W 와 "저장 안 함"이 알림만 띄움. 초안 자리에 빨간 글 | 고치지 않은 탭은 닫힘. 초안과 다른 이름으로 저장 단추가 보임. 폴더를 되돌리고 "프로젝트 다시 열기"를 누르면 편집기에서 이어짐. "저장 안 함"은 탭과 초안을 지움 |
| `before-recent`, `after-recent` 3회씩 | 결과를 회차별로 남기지 않아 재현 여부를 말할 수 없음(점검 때 재현됨) | 3회 모두 열고 닫은 네 화면의 목록이 맞음 |
| `before-view`, `after-view` | Git → 다른 프로젝트 → 돌아오면 파일 보기 | 고른 보기가 유지됨 |
| `after-late`, `after-late2` | 찍지 않음 | 켜 둔 채 폴더를 옮긴 뒤 "저장 안 함"으로 탭이 닫힘. 아래 두 가지는 남음 |

남은 것(이 묶음의 파일이 아니라 고치지 않음, `application.rs` 와 `domains/editor.rs` 는 fix-desktop-36 의 범위):

- **seen-1**: 켜 둔 채 폴더가 사라진 프로젝트에 저장하지 않은 문서가 있으면 종료 때 초안 저장이 `NotFound` 로 실패합니다. 드라이버 로그 `native exit draft mirror failed … NotFound`, `native direct exit failed: NotFound`(고치기 전후 같음). 마지막 자동 보관 뒤의 입력을 잃습니다. 창 닫기는 `application.rs` 가 같은 오류를 로그에만 쓰고 창을 다시 연결하므로 앱이 꺼지지 않을 것으로 보입니다(코드로만 확인). `persistence.rs` `write_mirror` 와 `file_actions::file_mirror_dirty` 가 폴더가 있어야 하는 `ensure_within_root` 를 씁니다. `missing_draft::draft_owner` 처럼 사라진 폴더를 받아들이면 됩니다.
- **seen-2**: 같은 상황에서 탭으로 돌아오면 저장하지 않은 본문 대신 "열린 프로젝트 루트 밖의 경로입니다"가 보입니다(`after-late-2.png`). 다시 켜면 초안이 보입니다. `domains/editor.rs` 의 `Reply::ObservedFile` 이 고친 문서에도 오류를 기록하기 때문입니다. 파일 하나만 바깥에서 지웠을 때 오류를 보이는 것은 `application-file-loading-tests.rs` 가 고정한 동작이라 함께 정해야 합니다.

## 7. 사용자 실기

- [ ] ⌘B 로 접고 ⌘Q 로 끈 뒤 다시 켜면 레일이 보이고 사이드바는 접혀 있습니다.
- [ ] 외장 디스크의 프로젝트에 저장하지 않은 편집을 두고 끈 뒤, 디스크를 빼고 켜면 초안이 보입니다. 디스크를 다시 꽂고 "프로젝트 다시 열기"를 누르면 이어집니다.
- [ ] 초안의 "초안을 다른 이름으로 저장…" 으로 다른 열린 프로젝트에 저장됩니다(OS 저장 대화상자).

## 8. 테스트 부채

- 폴더 자리에 같은 이름의 파일이 생긴 경우와 읽기 권한이 없는 폴더는 검사하지 않았습니다. 사라진 폴더로 보지 않아 전과 같이 동작합니다. 그런 신고가 있을 때 봅니다.
- 폴더가 돌아온 뒤 "다시 열기"를 누르지 않고 탭만 오가면 실패 표시가 남습니다. 원본은 편집기를 다시 띄울 때 파일을 다시 읽습니다(코드로만 확인). seen-2 를 고칠 때 함께 봅니다.
