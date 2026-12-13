# rw-shell C1 프로젝트·그룹·슬롯 명령과 대화상자

작성일 2026-12-04 · lane rw-shell(브랜치 `lane/rw-shell`, 커밋 `a680a494`) · 대상 ID `remote-web-C1` · 사양 `docs/research/2026-12-03-native-remote-web-unfreeze-spec.md` 1.3·6.1절 C1 행.

## 1. 대상과 원본 근거

C1은 사양 1.3절 shell 명령 40개 중 동결 당시 remote-web이 부르지 않던 19개를 명령 계층에 연결하고, UI crate에 이미 있던 그룹·표시 대화상자를 원격 셸에 붙이는 묶음입니다.

| 원본 동작 | 근거 |
| --- | --- |
| 명령 이름·인자 | `src/shared/api/bindings.ts` 8(`appGetInfo`), 49(`projectGetActive`), 125~131(`projectGroupCreate`·`projectGroupRename`·`projectGroupSetColor`), 148(`projectGroupDelete`), 216(`layoutCloseTab`), 236(`layoutOpenTabInSplit`), 784~785(`systemUsageGet`·`systemUsageBreakdown`) |
| 프로젝트 명령 래퍼 | `src/entities/project/project.ipc.ts` 11(`getProject`)·15(`openProject`)·17(`closeProject`)·19(`reorderProjects`)·23(`setProjectDisplay`) |
| 그룹 명령 래퍼 | `src/entities/project-group/project-group.ipc.ts` 8~24 |
| 그룹 생성 form | `src/features/project/project-group-dialog.tsx` 41~105 (열 때 이름 clamp·색 해석, Enter/확인은 정규화 이름이 있고 대기 중이 아닐 때만, 12색 토글) |
| 그룹 생성 제출 | `src/widgets/app-sidebar/app-sidebar.tsx` 124~128 (`members: [project]`) |
| 그룹 수정·삭제·열기 | `src/widgets/app-sidebar/sortable-project-group-header.tsx` 79~87(이름이 바뀌면 rename, 색 token이 바뀌면 setColor, 그 순서), 129~144(삭제 확인은 그룹만 삭제) |
| 표시 편집 form·제출 | `src/features/project/project-display-dialog.tsx` 59~, 사용처 `src/widgets/app-sidebar/sortable-project-icon.tsx` 206 |
| system usage | `src/widgets/system-usage-modal/system-usage-modal.tsx` 32(상세는 `systemUsageBreakdown`), 상태바는 C3 |
| 탭 닫기·분할 | `src/entities/layout/layout.ipc.ts` 20(`layoutCloseTab`)·36(`layoutOpenTabInSplit`) |

사양 1.3절의 19개는 `app_get_info`, `project_get`, `project_get_active`, `project_open`, `project_close`, `project_reorder`, `project_set_display`, `project_group_create`, `project_group_rename`, `project_group_set_color`, `project_group_set_members`, `project_group_delete`, `project_group_reorder`, `project_group_open`, `project_open_in_slot`, `layout_close_tab`, `layout_open_tab_in_split`, `system_usage_get`, `system_usage_breakdown`입니다.

## 2. 구현

### 2.1 명령 계층

`native/taide-remote-web/src/remote-domains/shell.rs`에 `Command` enum과 `Command::call()`을 두어 19개 명령의 이름과 인자를 한 곳에서 만듭니다. `send()`는 invoke 실패를 `AppError::Internal("<명령>: <오류>")`로 보고하고 `false`를 돌려줍니다.

| `Command` | 명령 | 인자 |
| --- | --- | --- |
| `AppInfo` | `app_get_info` | `null` |
| `Project` | `project_get` | `{"projectId"}` |
| `ActiveProject` | `project_get_active` | `null` |
| `OpenProject` | `project_open` | `{"path"}` |
| `CloseProject` | `project_close` | `{"projectId"}` |
| `ReorderProjects` | `project_reorder` | `{"ids"}` |
| `SetProjectDisplay` | `project_set_display` | `{"projectId", "patch"}` (`ProjectDisplayPatch`) |
| `CreateGroup` | `project_group_create` | `{"name", "color", "members"}` |
| `RenameGroup` | `project_group_rename` | `{"groupId", "name"}` |
| `SetGroupColor` | `project_group_set_color` | `{"groupId", "color"}` |
| `SetGroupMembers` | `project_group_set_members` | `{"groupId", "members"}` |
| `DeleteGroup` | `project_group_delete` | `{"groupId"}` |
| `ReorderGroups` | `project_group_reorder` | `{"ids"}` |
| `OpenGroup` | `project_group_open` | `{"groupId"}` |
| `OpenProjectInSlot` | `project_open_in_slot` | `{"request": {"path": null, "projectId", "targetSlot", "edge"}}` |
| `CloseTab` | `layout_close_tab` | `{"tabId"}` |
| `OpenTabInSplit` | `layout_open_tab_in_split` | `{"request": OpenTabInSplitRequest}` |
| `SystemUsage` | `system_usage_get` | `null` |
| `SystemUsageBreakdown` | `system_usage_breakdown` | `null` |

`State`는 19개 명령마다 메서드(`app_info`, `project`, `active_project`, `open_project`, `close_project`, `reorder_projects`, `set_project_display`, `create_group`, `rename_group`, `set_group_color`, `set_group_members`, `delete_group`, `reorder_groups`, `open_group`, `open_project_in_slot`, `close_tab`, `open_tab_in_split`, `system_usage`, `system_usage_breakdown`)를 가집니다.

`RemoteSurfaces::apply_intent`의 기존 top-level arm도 이 메서드를 거칩니다: `CloseProject`, `OpenProjectInSlot`, `SetProjectGroupMembers`, `ReorderProjects`, `ReorderProjectGroups`, `OpenProjectGroup`, `SetProjectDisplay`, `SelectRecentProject`의 `project_open`. 명령 표와 top-level 배선이 같은 `Command`를 쓰므로 인자가 갈라지지 않습니다.

### 2.2 그룹·표시 대화상자

- `State`가 `ProjectGroupDialog`, `ProjectGroupDeleteDialog`, `ProjectDisplayDialog`를 보유합니다. `NewProjectGroup`·`EditProjectGroup`·`DeleteProjectGroup`·`EditProjectDisplay` intent는 snapshot에 있는 항목일 때만 대화상자를 엽니다(원본에서 사라진 헤더/프로젝트는 대화상자를 열지 않음).
- `show_dialogs`가 표시 → 그룹 → 삭제 순서로 UI crate 대화상자를 그립니다. 표시 대화상자의 프로젝트 icon은 `taide_native_ui::icons::glyphs::Icons`를 지연 생성해 그리고, 생성 실패 시 icon만 비고 대화상자는 동작합니다.
- 그룹 생성 제출은 `project_group_create {name, color, members: [project]}`입니다.
- 그룹 수정 제출은 UI의 `GroupEdit`을 써서 **이름이 바뀐 경우에만** rename, **해석된 색 token이 바뀐 경우에만** setColor를 보내고 rename을 먼저 보냅니다. 바뀐 축이 없으면 쓰기 없이 대화상자를 닫습니다.
- 그룹 삭제는 확인 뒤 `project_group_delete {groupId}` 하나만 보냅니다.
- 표시 편집은 UI 대화상자가 만든 `ProjectDisplayPatch`를 그대로 `project_set_display`에 넘깁니다(쓰지 않는 축은 `""`로 지우는 원본 규칙 그대로).
- snapshot에서 그룹/프로젝트가 사라지면 열려 있던 수정·삭제·표시 대화상자를 닫습니다(원본 header unmount와 같은 정리).
- 대화상자 상태가 프레임 사이에 유지되도록 `web-entry::Contents`가 `RemoteState`를 보유하고 `RemoteSurfaces::new`에 `&mut RemoteState`를 넘깁니다. `Contents::show`는 `NativeShell::show` → intent dispatch → `show_dialogs` 순서로 호출합니다.

## 3. 검사

### 3.1 실패를 먼저 확인한 새 검사

`src/remote-domains/shell.rs`의 `#[cfg(test)] mod shell_tests`에 5건을 먼저 넣고 구현 전에 실행했습니다.

- 명령: `cargo test --quiet --manifest-path native/taide-remote-web/Cargo.toml --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-shell -- shell_tests`
- 결과: exit 101, `error: could not compile 'taide-remote-web' (lib test) due to 63 previous errors` (`Command`·`State` 메서드·대화상자 필드가 없다는 E0433/E0599/E0609/E0061).

구현 뒤 같은 명령은 5 통과입니다.

### 3.2 새 검사 목록

| 검사 | 확인 |
| --- | --- |
| `shell_명령_19개는_원본_명령_이름과_인자를_보존한다` | 19개 `Command`의 명령 이름과 JSON 인자(위 표) |
| `shell_state_메서드는_19개_명령을_보낸다` | 19개 메서드가 표 순서대로 정확히 19개 invoke를 냄 |
| `그룹과_표시_대화상자는_스냅샷_항목으로만_열린다` | 없는 project/group은 열지 않고, 있는 항목은 create/edit/delete/display로 열림 |
| `그룹과_표시_제출은_바뀐_축만_원본_순서로_보낸다` | create의 members, 수정의 rename→setColor, 변경 없음 무쓰기, 삭제 1건, 표시 patch |
| `shell_명령_전송_실패는_오류로_보고한다` | invoke 실패 시 오류 보고 1회, 명령 기록 없음 |

### 3.3 실행 결과

| 명령 | 결과 |
| --- | --- |
| `cargo test --quiet --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-shell` | exit 0. lib 9 + 통합 53 = **62 통과**, 실패 0 |
| `cargo fmt --manifest-path native/taide-remote-web/Cargo.toml -- --check` | exit 0 |
| `cargo check --quiet --manifest-path native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --features web-entry --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/rw-shell` | exit 0 |

경고는 기존 외부 crate(vendored eframe `homepage`, egui-input `f32::EPSILON`)뿐입니다. Cargo.toml·Cargo.lock은 바꾸지 않았습니다.

## 4. 남은 것

- C2(환영·경로로 열기·닫기 확인): `RequestCloseTab`/`RequestCloseTabs`는 아직 `State`의 빈 메서드이고 `layout_close_tab`은 명령 표에만 있습니다. 경로로 열기 대화상자와 `project_open` 호출 화면, 환영 화면의 `app_get_info`·`project_get`·`project_get_active`, 탭 닫기 확인이 C2입니다.
- C3(상태바·시스템 사용량·zen): `system_usage_get`·`system_usage_breakdown`은 명령 표에만 있고 3초 폴링·상세 대화상자·상태바는 C3입니다.
- C4(명령 팔레트·키맵): 팔레트의 그룹/표시/슬롯 명령 실행 경로는 C4입니다.
- 다른 영역: `layout_open_tab_in_split`은 탐색기·터미널 lane이, `project_get` 상세는 project query 화면이 씁니다. C1은 명령 계약만 준비했습니다.
- 브라우저 실기(D11): 실제 페이지에서 그룹 생성/수정/삭제와 표시 편집 대화상자가 열리고, 확인·취소·Enter·12색·icon picker가 동작하며, 명령이 왕복하고, 서버 오류 때 원본과 같은 toast가 뜨는지. 자동 검사는 상태·제출·인자 표까지입니다.
- `show_dialogs`의 실제 egui 프레임 렌더와 `close_missing_dialogs`는 host 검사에 없습니다. 대화상자 내부 동작은 UI crate의 `project-group-dialog-tests.rs`·`project-display-dialog-tests.rs`가 이미 검사하고, C1 검사는 원격 상태·명령 배선을 봅니다.
- 원본과 다르게 둔 점: 원본은 서버 쓰기 실패 시 대화상자를 연 채 오류 toast를 띄웁니다. 원격은 WS invoke가 전송 단계에서 성공하면 대화상자를 닫으므로(그룹 생성·수정·삭제·표시 모두), 서버가 나중에 거부한 응답은 대화상자를 되돌리지 못하고 오류 toast만 남깁니다. 전송 자체가 실패하면 대화상자를 유지합니다. 그룹 수정에서 rename 전송이 실패하면 setColor를 보내지 않지만, rename이 서버에서 거부되어도 setColor는 이미 전송될 수 있습니다. 서버 응답을 기다려 대화상자를 되돌리는 처리는 후속 결정이 필요합니다.
    - 갱신(2026-12-13, base-protocol-11·shell-5): 이 문장을 쓴 시점의 코드에는 그룹·표시 명령의 서버 거부를 알리는 경로가 없었습니다(`FORBIDDEN_TOAST_COMMANDS` 6개에 들지 않음). 지금은 `RemoteActions::invoke`로 보낸 모든 명령을 `remote_surfaces::RemoteRequests`가 원본 처리 표(`rejection`)로 분류해, 원본이 `toast.error(describeIpcError)`를 띄우는 그룹·표시·슬롯 명령의 거부를 오류 toast로 올립니다. 검사: `remote_surfaces_tests::그룹_표시_슬롯_명령의_서버_거부는_오류_toast이고_원본이_무시하는_명령은_조용하다`. 대화상자를 응답까지 열어 두는 처리는 여전히 없습니다(rw-fix-shell 몫, `docs/quality-assurance/2026-12-13-native-lane-rw-fix-protocol-errors.md` 6절).
- `app_get_info`는 원본 TS에서 직접 호출처를 찾지 못했습니다(바인딩만 있음). 명령 계약은 데스크톱 앱 메뉴·환영 화면 대응을 위해 준비했습니다.
