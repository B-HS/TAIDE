# rw-fix-explorer / tree: 원격 탐색기 트리와 파일 조작

> 2026-12-13 검토(`docs/quality-assurance/2026-12-13-native-cheap-model-range-review.json`)에서 이 묶음에 배정한 finding 13건의 전문입니다. `bun docs/utils/2026-12-13-native-fix-lane-plan.ts`가 만든 파일이므로 직접 고치지 않습니다.
> 줄 번호는 검토 시점(3b5fdeef) 기준입니다.
## explorer-search-1 (confirmed, critical, correctness)

- 위치: `native/taide-remote-web/src/explorer-ui.rs:388`
- 제목: 원격 탐색기에서 tree_toggle·tree_refresh·tree_collapse_all 응답 page를 버려 폴더 펼치기·접기·새로고침·모두 접기가 화면에 반영되지 않음

### 근거

explorer-ui.rs:374-399 `sent()`는 `Request::Rows | Request::Reveal`만 `Pending::Page(key)`로 기억하고 `| Request::Toggle { .. } | Request::Refresh { .. } | Request::Collapse { .. } => {}`로 버립니다. remote-surfaces.rs:787-793은 이 요청들을 invoke한 뒤 `ui.sent(seq, request)`만 부릅니다. 서버는 crates/taide-runtime/src/tree_actions.rs:105-123 `tree_toggle`(그리고 125-140 collapse_all, 162-180 refresh)에서 이벤트 없이 `Ok(service::full_page(tree))`만 응답으로 돌려줍니다. browser-editor.rs:2263 `self.explorer.response(*seq, result)`는 pending이 없으니 false를 돌려주고 page는 갱신되지 않습니다. 생성·이름 변경·붙여넣기 뒤 follow-up `Request::Refresh`(explorer-ui.rs:462-495)의 응답도 같은 이유로 버려집니다. 덧붙여 remote-surfaces.rs:672·685·692의 key는 `MountKey::new(project, ExplorerMount::Slot(&mount))`인데 `mount = slot.mount`는 `ShellSlotId::new()`로 만든 무작위 id라서(explorer-ui.rs:336) 응답을 기억하더라도 slot 저장 key와 맞지 않습니다.

### 실패 시나리오

원격 브라우저에서 접힌 폴더 행을 클릭(또는 ArrowRight) → `tree_toggle`이 전송되고 서버 트리 상태는 바뀌지만 응답 page를 버려 화면 행은 그대로 → 폴더가 펼쳐지지 않습니다. 관련 없는 `fs:changed`가 와서 `tree_rows`를 다시 불러올 때에야 펼쳐집니다. 툴바의 Refresh·Collapse All도 눈에 보이는 변화가 없습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

Toggle/Refresh/Collapse를 `Pending::Page`로 기억하고 응답 page를 slot에 반영하세요. explorer()가 요청 key를 무작위 `slot.mount`가 아니라 실제 mount로 만들게 하고, Toggle 응답에서 `explorer.toggle_finished`도 부르세요.

### 확인 명령 제안

tests/explorer-ui.rs에 tree_toggle 응답(Ok Json page)을 `ui.response(seq, …)`에 넣고 `ui.page(&key)`의 expanded 행을 단언하는 검사를 추가한 뒤 `cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --locked --offline --test explorer-ui`

### 반증 검증 사유

explorer-ui.rs:374-398 sent()는 Rows/Reveal만 Pending::Page로 남기고 Toggle/Refresh/Collapse는 `{}`로 버립니다. remote-surfaces.rs:787-793이 invoke 뒤 ui.sent만 부르므로 response()(440-443)는 pending이 없어 false를 돌려줍니다. 서버 tree_actions.rs:105-123, 125-140, 162-180은 이벤트 없이 full_page만 응답하고, remote-files.rs:187-225도 respond만 합니다. 그래서 fs:changed가 따로 오기 전에는 펼치기·접기·새로고침이 화면에 반영되지 않습니다. 또 remote-surfaces.rs:667-672의 key는 무작위 ShellSlotId::new()(explorer-ui.rs:336)인 slot.mount로 만들어, begin()의 실제 mount key(332)와 달라 pending을 남겨도 slots.get_mut이 실패합니다. 주장대로 성립합니다.

## explorer-search-3 (confirmed, critical, unwired)

- 위치: `native/taide-native-ui/src/explorer.rs:879`
- 제목: 원격이 create_finished·rename_finished·toggle_finished를 부르지 않아 첫 만들기·이름 변경 뒤 탐색기 파일 조작이 영구히 막힘

### 근거

explorer.rs:879 `self.pending_create = Some(request.clone());`, :992 `self.pending = Some(request.clone());`, :791 `self.pending_parent = Some((parent.clone(), kind));`. 이 값은 create_finished(883-901)·rename_finished(996-1014)·toggle_finished(824-845)에서만 지워집니다. 이후 start_create(765-768)와 start_rename(939-941)은 `if self.pending.is_some() || self.pending_create.is_some() || self.pending_parent.is_some() { return }`로 막히고, keyboard()는 1386행 `&& self.pending_parent.is_none()` 조건 때문에 실행되지 않습니다. remote-web 전체에 `create_finished|rename_finished|toggle_finished|paste_finished` 호출이 없습니다(rg 0건). explorer-ui.rs:455-501의 `response()`는 follow-up 요청만 만듭니다. 데스크톱은 domains/explorer_search.rs:750·1111·1123·1335·1343·1483·1505에서 이 함수들을 부릅니다.

### 실패 시나리오

원격에서 New File → 이름 입력 → Enter → file_create 성공. 그러나 draft 입력 행이 그대로 남고 이후 New File·New Folder·Rename(F2/Enter)이 모두 무시됩니다. 접힌 폴더에서 New File을 고르면 Toggle만 나가고 draft가 끝내 나타나지 않습니다. 이때 pending_parent가 남아 트리 키보드(화살표·Enter·⌘⌫)도 페이지를 새로 고칠 때까지 죽습니다. 이름 변경 뒤에는 옛 경로의 rename 입력 행이 목록 끝에 계속 남습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

Create/Rename 응답의 성공·실패를 해당 slot의 `explorer.create_finished/rename_finished(request, result)`로 돌려주세요. 실패면 오류 문자열을 넘기세요. Toggle 응답에서는 `toggle_finished(path, page)`를 부르세요.

### 확인 명령 제안

egui Context로 explorer()를 2프레임 돌려 Create 뒤 성공 응답을 넣고, 다음 start_create가 Action을 내는지 단언하는 host 검사

### 반증 검증 사유

remote-web 전체에 create_finished·rename_finished·toggle_finished·paste_finished 호출이 없습니다(rg 0건, 정의는 native-ui explorer.rs:629,824,883,996). commit_create(explorer.rs:879)는 pending_create를, commit_rename(992)은 pending을, start_create(791)는 pending_parent를 세우며 이는 *_finished에서만 해제됩니다. start_create(765)와 start_rename(939)이 이 값이 있으면 즉시 return하므로 첫 만들기·이름 변경 뒤 이후 조작이 막힙니다. 접힌 폴더에 New File을 하면 Toggle만 나가고 응답이 버려져(1번) pending_parent가 남아 draft가 영원히 나타나지 않습니다. 데스크톱은 domains/explorer_search.rs에서 이 함수들을 호출합니다.

## explorer-search-4 (confirmed, high, unwired)

- 위치: `native/taide-remote-web/src/remote-surfaces.rs:655`
- 제목: 원격 Explorer에 root·title을 설정하지 않아 프로젝트 루트에서 만들기·빈 영역 붙여넣기가 조용히 실패함

### 근거

explorer.rs:776 `None => self.root.clone()?`, :778-785는 parent가 root도 아니고 rows에도 없으면 `return None`, :658 paste의 `None => self.root.clone()?`, :1263-1266 header caption은 `self.title.clone().unwrap_or_else(..."explorer.title")`. 데스크톱은 domains/explorer_search.rs:1909-1910에서 `explorer.root = Some(entry.root.clone()); explorer.title = Some(entry.name.clone());`로 설정합니다. remote-web에는 `explorer.root`·`.title =` 대입이 없습니다(rg 0건). remote-surfaces.rs:655는 그대로 `slot.explorer.show_with_icons(...)`를 부릅니다.

### 실패 시나리오

원격에서 아무것도 선택하지 않고 툴바 New File을 누르거나, 빈 영역을 더블클릭·우클릭해 New File을 고르거나, 최상위 파일을 선택한 채 New Folder → start_create가 None을 돌려줘 아무 일도 일어나지 않습니다. 빈 영역 Paste도 무동작이고, 헤더에는 프로젝트 이름 대신 EXPLORER가 보입니다. Copy Relative Path와 Find in Folder도 relative_path가 None이라 Action이 나오지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

begin()이나 explorer()에서 snapshot의 ProjectRef(root, name)로 `slot.explorer.root/title`을 매 프레임 채우세요.

### 확인 명령 제안

page를 넣은 slot에서 toolbar New File 클릭을 흉내 내 CreateDraft가 생기는지 단언하는 host 검사

### 반증 검증 사유

explorer.rs:582 root는 pub 필드이고 start_create(776)·paste_request(658)·relative_path(754)가 root에 의존합니다. 데스크톱만 domains/explorer_search.rs:1909-1910에서 root·title을 설정하며 remote-web에는 `explorer.root`·`.title =` 대입이 없습니다(rg 0건). remote-surfaces.rs:655는 설정 없이 show_with_icons를 호출합니다. 선택이 없거나 최상위 항목을 선택한 New File/Folder는 start_create가 None을 돌려줍니다. 선택한 하위 폴더나 중첩 파일의 만들기는 동작하므로 영향은 루트 쪽에 집중됩니다. 빈 영역 Paste와 Copy Relative Path도 같은 이유로 실패합니다.

## explorer-search-8 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/explorer-ui.rs:577`
- 제목: set_view·open_search가 아이콘 없는 SlotState를 먼저 만들면 해당 사이드바가 영구히 빈 화면

### 근거

explorer-ui.rs:577-593 `set_view`와 595-612 `open_search`는 `or_insert_with(|| SlotState { … icons: None, nav_icons: None, … })`로 slot을 만듭니다. begin()(333-345)은 slot이 없을 때만 `icons: Icons::new().ok(), nav_icons: NavigationIcons::new().ok()`를 채우고, 이미 있으면 그대로 씁니다. remote-surfaces.rs:564-566 `let Some(nav_icons) = slot.nav_icons.as_mut() else { return; };`은 view 전환 줄도 그리기 전에 빠져나갑니다. remote-domains/explorer_search.rs:44·50·67·74가 ShowExplorer/OpenSearch intent에서 이 함수들을 부릅니다.

### 실패 시나리오

사이드바가 숨겨진 채 원격을 연 뒤 Show Explorer(⇧⌘E)나 Search(⇧⌘F) 명령 → intent가 아이콘 없는 slot을 먼저 만듦 → 사이드바가 보이게 된 뒤 explorer()가 바로 return → 그 slot의 탐색기·검색 패널은 페이지를 새로 고칠 때까지 빈 화면입니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

slot 생성을 한 생성자로 모아 항상 Icons/NavigationIcons를 만들거나, begin()에서 None이면 채우세요.

### 확인 명령 제안

`ui.set_view(...)` 뒤 `begin`→explorer() 1프레임 렌더에서 sidebar switch 응답이나 shape가 생기는지 단언하는 host 검사

### 반증 검증 사유

explorer-ui.rs:577-612의 set_view·open_search는 slot이 없으면 icons:None, nav_icons:None으로 SlotState를 만들고, begin()(333-345)은 slot이 이미 있으면 아이콘을 채우지 않습니다. remote-surfaces.rs:564-566은 nav_icons가 None이면 switch도 그리기 전에 return합니다. remote-domains/explorer_search.rs:42-75의 ShowExplorer/OpenSearch intent가 key(MountKey::new(project, Slot(slot)))를 begin과 동일하게 만들어 같은 slot을 공유합니다. 다만 intent가 첫 렌더보다 먼저 와야 하므로(사이드바가 숨겨진 채 시작 등) 전제 조건이 한정되어 high가 아니라 medium입니다.

## explorer-search-10 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/explorer-ui.rs:175`
- 제목: 붙여넣기 충돌 이름을 보이는 행만으로 한 번 계산하고 destinationExists에서 재시도하지 않아 접힌 폴더로 붙여넣기가 조용히 실패

### 근거

explorer.rs:668-673 sibling_names는 `page.rows.iter().filter(|row| parent_dir(&row.path) == target)`로 보이는 행만 모읍니다. explorer-ui.rs:175-193은 `unique_name(...)`을 한 번 계산해 `file_copy`를 보냅니다. 서버 crates/taide-file/src/service.rs:241-243은 `if to.symlink_metadata().is_ok() { return Err(destination_exists_error(to)); }`로 거부합니다. 데스크톱 explorer_clipboard.rs:99-147은 `DESTINATION_ATTEMPT_LIMIT`(8)까지 `taken.insert(name)` 후 재시도합니다.

### 실패 시나리오

`src/main.rs`를 복사 → 접힌 `src` 폴더 행에 붙여넣기 → sibling_names가 비어 `to=/…/src/main.rs` → 서버가 destinationExists로 거부 → 응답을 삼켜(9번) 사용자는 아무 결과도 보지 못합니다. 데스크톱은 `main copy.rs`를 만듭니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

destinationExists 응답이면 이름을 taken에 넣고 재시도하세요(최대 8회). 또는 서버 측 고유 이름 경로를 쓰세요.

### 확인 명령 제안

Paste pending에 destinationExists Err 응답을 넣고 `main copy.rs`로 재요청하는지 단언

### 반증 검증 사유

explorer.rs:668-673 sibling_names는 보이는 page.rows만 모으고, explorer-ui.rs:175-193 Paste.call()은 unique_name을 한 번만 계산해 file_copy를 보냅니다. 서버 taide-file/src/service.rs:241-243은 대상이 있으면 destination_exists_error로 거부하고, 데스크톱 explorer_clipboard.rs:12·99는 DESTINATION_ATTEMPT_LIMIT(8)까지 재시도합니다. 원격은 Err 응답을 버리므로(9번) 접힌 폴더로 붙여넣기가 조용히 실패합니다. 덧붙이면 Request::Paste는 clipboard가 Cut이어도 항상 file_copy만 보냅니다.

## explorer-search-11 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/explorer-ui.rs:354`
- 제목: tree_rows 실패 시 매 프레임 재요청하고, root_missing 프로젝트에 show_missing 화면이 없음

### 근거

explorer-ui.rs:354-357 `if !has_page && self.requested_rows.insert(key.clone()) { frame.requests.push(Request::Rows { key }); }`. 실패 응답(446-447)과 invoke 실패(434-436)는 requested_rows만 지우고 page는 None으로 남겨, 다음 begin()에서 다시 보냅니다. remote-surfaces.rs:646-648은 page가 None이면 return이고 `Explorer::show_missing`(explorer.rs:1098)을 부르는 경로가 없습니다. 데스크톱은 tree_failures로 missing 화면을 그립니다(domains/explorer_search.rs:736).

### 실패 시나리오

프로젝트 루트가 지워진 상태로 원격 접속 → tree_rows가 NotFound로 실패 → 응답이 올 때마다 다시 그리고 다시 요청해 서버에 tree_rows가 반복해서 몰림 → 탐색기는 'project root missing/다시 열기' 대신 빈 화면입니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

실패를 slot에 기록해 재요청을 멈추고(fs 이벤트나 명시적 새로고침 때만 재시도), root_missing이거나 실패면 show_missing을 그리세요.

### 확인 명령 제안

Rows Err 응답 뒤 다음 begin()이 Rows를 다시 내지 않는지 단언

### 반증 검증 사유

explorer-ui.rs:446-447은 응답이 Err여도 requested_rows에서 key를 지우고 page는 None으로 남기며, begin()(354-357)은 page가 없으면 다음 프레임에 다시 Rows를 보냅니다. 실패 응답마다 반복 요청하는 루프가 성립합니다. remote-web에는 show_missing 호출이 없어(rg 0건) remote-surfaces.rs:646-648은 page가 None이면 빈 화면으로 return합니다. root_missing 화면이 없습니다.

## explorer-search-12 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/explorer-ui.rs:544`
- 제목: 재연결 뒤 탐색기 page·검색 상태를 다시 받지 않음

### 근거

explorer-ui.rs:544-549 `disconnected()`는 requested_rows·pending·confirmation·follow_ups만 비우고 slot.page, channels, Panel 상태는 그대로 둡니다. begin()(354)은 page가 있으면 다시 요청하지 않습니다. browser-editor.rs:2095-2113 Connected 처리에는 explorer 무효화가 없습니다.

### 실패 시나리오

원격 연결이 끊긴 동안 데스크톱에서 파일을 추가·삭제 → 재연결 → fs:changed는 이미 지나가 원격 트리는 끊기기 전 목록을 계속 보여 줌 → 없는 파일을 열려 하거나 새 파일이 안 보입니다. 끊기기 전에 Running이던 검색 패널도 Running으로 남습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

Connected에서 모든 프로젝트에 invalidate_project/tree_rows를 보내고, 실행 중이던 search Panel은 stop()이나 Failed 처리하세요.

### 확인 명령 제안

disconnected()→Connected 시나리오에서 tree_rows 재요청을 단언하는 browser-editor 검사

### 반증 검증 사유

explorer-ui.rs:544-549 disconnected()는 requested_rows·pending·confirmation·follow_ups만 비우고 slot.page와 검색 Panel 상태는 유지합니다. browser-editor.rs:2067-2075 reconnect()와 Connected 처리(2095-2131)에도 explorer 무효화나 Rows 재요청이 없습니다. 끊긴 동안의 변경은 재연결 뒤 반영되지 않고, Running이던 검색 패널은 stop()되지 않아 Running으로 남습니다.

## explorer-search-13 (confirmed, medium, spec-deviation)

- 위치: `native/taide-remote-web/src/explorer-ui.rs:518`
- 제목: fs:changed마다 page를 None으로 지워 탐색기가 깜빡이고 draft 입력 포커스를 잃으며, from_app 변경도 전체 재조회

### 근거

explorer-ui.rs:516-519 `slot.page = None;` 뒤 remote-surfaces.rs:646-648 `let Some(page) = slot.page.as_ref() else { return; };`라서 헤더·툴바·행이 모두 사라집니다. :534-542 `event()`는 FsChange의 `from_app`을 보지 않고 모든 fs:changed에서 무효화합니다. crates/taide-infra/src/self_write.rs:15-21·66은 앱 자체 쓰기를 from_app으로 표시해 불필요한 트리 새로고침을 피하려는 장치라고 적었습니다.

### 실패 시나리오

원격에서 새 파일 이름을 입력하는 중에 저장·빌드 등으로 fs:changed 발생 → 다음 응답이 올 때까지 탐색기가 비었다가 다시 나타남 → TextEdit이 한 프레임 이상 그려지지 않아 포커스를 잃고 타이핑이 사라집니다. 원격 편집기에서 저장할 때마다 트리 전체가 깜빡입니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

page를 지우지 말고 이전 page를 유지한 채 재조회하세요(stale-while-revalidate). from_app 변경은 원본처럼 건너뛰거나 해당 dir만 갱신하세요.

### 확인 명령 제안

event(fs:changed) 뒤에도 `ui.page(&key).is_some()`인지 단언하는 검사

### 반증 검증 사유

explorer-ui.rs:516-519 invalidate_project는 page=None으로 만들고, remote-surfaces.rs:646-648은 page가 없으면 탐색기를 그리지 않고 return합니다. FsEvent(641-645)는 project_id만 읽고 from_app을 보지 않습니다. 원본 src/app/providers/ipc-sync-provider.tsx:148 isSelfEchoWithoutTreeImpact는 fromApp && modified를 건너뜁니다. 따라서 원격 저장마다 트리가 한 번 이상 비는 깜빡임이 코드상 성립합니다. 입력 포커스 상실은 egui 동작에 의존하므로 실행 확인이 필요하지만 깜빡임 자체는 확인됩니다.

## explorer-search-14 (confirmed, medium, spec-deviation)

- 위치: `native/taide-remote-web/src/explorer-ui.rs:446`
- 제목: Reveal 응답이 page만 바꾸고 대상 경로를 선택·스크롤하지 않음

### 근거

explorer-ui.rs:446-454 `Pending::Page(key)`는 `slot.page = Some(page);`만 합니다. 데스크톱 domains/explorer_search.rs:767-772는 `explorer.select_path(&page.rows, &path);`(rename이면 `start_rename`)까지 합니다. remote-domains/explorer_search.rs:23-31은 path를 Pending에 넘기지 않습니다. E1 문서는 rename 플래그 무시만 기록했고 선택·스크롤 누락은 적지 않았습니다.

### 실패 시나리오

원격에서 탭 우클릭 'Reveal in Explorer' → 상위 폴더는 펼쳐지지만(응답 page 반영) 대상 파일은 선택·하이라이트·스크롤되지 않음 → 긴 트리에서는 어디 있는지 보이지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

Reveal pending에 path와 rename을 담고, 응답에서 `explorer.select_path`(rename이면 start_rename)를 부르세요.

### 확인 명령 제안

Reveal 응답 뒤 `slot.explorer.selected == Some(path)` 단언

### 반증 검증 사유

remote-domains/explorer_search.rs:23-31은 path를 explorer_ui::reveal에 넘기지만 Request::Reveal 응답은 Pending::Page(key)로만 처리되어(explorer-ui.rs:446-454) slot.page만 갱신됩니다. 데스크톱의 select_path(explorer.rs:749)에 해당하는 선택·스크롤 호출이 remote-web에 없습니다. rename 플래그도 버립니다. 대상 항목이 선택·하이라이트되지 않습니다.

## explorer-search-15 (confirmed, medium, unwired)

- 위치: `native/taide-remote-web/src/remote-surfaces.rs:655`
- 제목: 원격이 explorer_toolbar::show_tooltips를 부르지 않아 이름 검증 오류(중복·금지 문자)가 표시되지 않음

### 근거

explorer.rs:862-868은 이름이 틀리면 `draft.input.error = Some(...)`로 두고 Action 없이 반환합니다. 1942-1961은 그것을 `output.validation_error`로 노출합니다. 데스크톱은 domains/explorer_search.rs:1989-1994에서 `crate::explorer_toolbar::show_tooltips(&output, …)`로 controlled tooltip을 띄웁니다. remote-surfaces.rs:655-666은 output의 actions만 쓰고 toolbar·validation_error·검색 패널 output.tooltips는 버립니다.

### 실패 시나리오

원격에서 이미 있는 이름이나 `a:b`로 New File → Enter → 아무 반응도 메시지도 없음 → 사용자는 왜 안 만들어지는지 알 수 없습니다. 툴바 버튼 툴팁도 나오지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

RemoteActions에 tooltips Provider를 받아 `taide_native_ui::explorer_toolbar::show_tooltips(&output.toolbar, output.input.as_ref(), output.validation_error.as_deref(), …)`를 부르세요.

### 확인 명령 제안

중복 이름 commit 프레임에서 controlled tooltip shape나 AccessKit invalid=true를 단언

### 반증 검증 사유

explorer.rs에서 이름 검증 오류는 draft.input.error에만 담기고 output.validation_error(1943-1960)로 노출됩니다. 데스크톱은 domains/explorer_search.rs:1989-1994에서 explorer_toolbar::show_tooltips로 표시하지만, remote-web에는 validation_error·explorer_toolbar 참조가 없습니다(rg 0건). remote-surfaces.rs:655-666은 output.actions만 사용하므로 중복 이름·금지 문자 오류 메시지와 툴바 툴팁이 나오지 않습니다. 입력 행의 시각적 invalid 표시가 있는지는 실행해 봐야 알 수 있어 영향은 메시지 부재로 한정했습니다.

## explorer-search-17 (confirmed, medium, spec-deviation)

- 위치: `native/taide-remote-web/src/remote-surfaces.rs:732`
- 제목: 컨텍스트 메뉴의 Copy Path·Copy Relative Path·Open to the Side·Open With·Reveal·Compare·File History가 메뉴에 보이지만 원격에서 무동작

### 근거

remote-surfaces.rs:732 `_ => {}`가 `Action::CopyText`, `OpenToSide`, `OpenWith`, `RevealPath`, `OpenInBrowser`, `OpenInTerminal`, `SelectForCompare`, `CompareWithSelected`, `FileHistory`를 모두 버립니다. explorer.rs:1675-1836은 이 항목을 원격에서도 메뉴에 그립니다. 사양 94행은 경로 복사를 explorer-search 범위로 두고 실패 toast `common.copyFailed`를 요구합니다. 289행 B1은 RevealPath를 원본처럼 보내 Forbidden toast를 보이라고 합니다. 데스크톱 domains/explorer_search.rs:2175-2302는 모두 처리합니다. E1 문서는 'Create/Rename/Delete/Paste/FindInFolder 등은 E2/E3까지 무시'라고만 적었습니다.

### 실패 시나리오

원격 탐색기에서 파일 우클릭 → Copy Path 클릭 → 클립보드에 아무것도 들어가지 않고 실패 toast도 없음. Reveal in Finder도 Forbidden toast 없이 무동작입니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

CopyText는 `actions.copy_text`(실패 시 copyFailed), RevealPath·OpenInBrowser는 원본 명령 전송과 Forbidden toast, OpenToSide·OpenWith·Compare·FileHistory는 대응 intent나 명령으로 연결하거나 메뉴에서 숨기세요.

### 확인 명령 제안

Action::CopyText를 넣은 explorer() 결과에 copy_text 호출이 기록되는지 Recorder로 단언

### 반증 검증 사유

explorer.rs:213-232 Action에 CopyText, OpenToSide, OpenWith, RevealPath, OpenInBrowser, OpenInTerminal, SelectForCompare, CompareWithSelected, FileHistory가 있고, remote-surfaces.rs:668-733은 Toggle/Refresh/Collapse/Create/Rename/Paste/RequestDelete/Open만 처리한 뒤 `_ => {}`로 나머지를 버립니다. 메뉴에는 항목이 그려지지만 클릭하면 무동작입니다. E1·E2·E3 QA 문서에는 CopyText·Compare 등 이 항목들이 언급되지 않아(rg 0건) 차이로 기록되지도 않았습니다.

## test-quality-2 (confirmed, high, correctness)

- 위치: `native/taide-remote-web/src/explorer-ui.rs:374`
- 제목: 탐색기 폴더 펼치기·접기·모두 접기·새로고침 응답 페이지가 버려져 화면이 갱신되지 않음

### 근거

explorer-ui.rs:374-399 ExplorerUi::sent 는 Rows 와 Reveal 에만 Pending::Page 를 넣고 Toggle, Refresh, Collapse 는 빈 arm({})입니다. Tauri 쪽 tree_toggle, tree_refresh, tree_collapse_all 은 새 TreeRowPage 를 응답으로 돌려주고(src-tauri/src/domain/tree/commands.rs 27-55, 72-80) 이벤트는 내지 않습니다(crates/taide-runtime/src/tree_actions.rs 에 emit 없음). browser-editor.rs:2263 의 explorer.response 는 pending 에 없는 seq 라 false 를 돌려주고 응답은 다른 소비자로 흘러 버려집니다. UI crate Explorer 구조체(explorer.rs:578-600)에는 펼침 상태 필드가 없어 로컬 낙관 갱신도 없습니다. 검사 explorer-ui.rs 134-199 의 toggle_요청_... 는 나가는 명령 인자만 보고 응답을 page 에 반영하는지는 보지 않습니다. E1 QA 문서가 확장/접기를 실기 항목으로만 적어 둔 탓에 자동 검사에서 놓쳤습니다.

### 실패 시나리오

원격 탐색기에서 src 폴더 행을 클릭하면 tree_toggle 이 서버에 도달해 expanded 집합은 바뀌지만 응답 페이지를 버려 화면 행은 그대로입니다. 파일 시스템 변경이 없으므로 fs:changed 도 오지 않아 다음 무효화 전까지 접기·펼치기가 전혀 보이지 않습니다. 모두 접기와 새로고침 버튼도 같습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

Toggle, Refresh, Collapse 를 Pending::Page(key) 로 등록해 응답 페이지를 slot.page 에 반영합니다.

### 확인 명령 제안

explorer-ui.rs 검사에 Request::Toggle 을 sent(seq) 한 뒤 ui.response(seq, Ok(Json(page))) 를 주고 ui.page(&key) 가 새 페이지인지 단언하는 검사를 추가합니다. 현재는 실패해야 합니다.

### 반증 검증 사유

explorer-ui.rs:374-399 sent() 는 Rows/Reveal 만 Pending::Page 로 넣고 Toggle/Refresh/Collapse 는 빈 arm 입니다. browser-editor.rs:222-241 send_explorer_request 와 remote-surfaces.rs:787-793 도 explorer.sent 만 부릅니다. src-tauri/src/domain/tree/commands.rs:27-80 의 tree_toggle/tree_collapse_all/tree_refresh 는 TreeRowPage 를 돌려주고, crates/taide-runtime/src/tree_actions.rs 에는 emit 이 없습니다(rg 결과 0건). UI explorer.rs 의 펼침 표시는 row.expanded(409, 2184)에서만 오므로 로컬 낙관 갱신도 없습니다. 따라서 응답 페이지는 explorer-ui.rs:441 에서 false 로 빠져 버려지고 화면은 그대로입니다. Create/Rename/Paste 성공 뒤 follow-up Refresh(462, 486, 492)도 같은 이유로 결과가 반영되지 않습니다. tests/explorer-ui.rs:172-199 는 나가는 인자만 확인합니다.

## test-quality-10 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/explorer-ui.rs:516`
- 제목: fs:changed 마다 페이지를 지워 재조회가 끝날 때까지 탐색기가 빈 화면이 됨(검사가 이를 고정)

### 근거

explorer-ui.rs:516-521 invalidate_project 는 slot.page = None 으로 지우고 재요청을 반환합니다. remote-surfaces.rs:646-648 은 slot.page 가 None 이면 return 해 아무것도 그리지 않습니다. explorer-ui.rs 검사 202-218 은 fs_changed 뒤 ui.page(&key).is_none() 을 정상 동작으로 단언합니다. 응답이 없거나 실패하면(failed 는 requested_rows 만 비움) 다음 begin 까지 계속 빈 상태입니다. 데스크톱 native 와 원본은 이전 행을 유지하고 갱신합니다.

### 실패 시나리오

빌드나 git 작업으로 fs:changed 가 연속해서 오면 탐색기가 매번 비었다가 다시 채워지고, tree_rows 요청 하나가 실패하면 새로고침 전까지 탐색기가 빈 채로 남습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

무효화 시 page 는 유지하고 재조회 응답이 오면 교체합니다.

### 확인 명령 제안

explorer-ui 검사에서 fs:changed 직후 ui.page(&key) 가 이전 페이지를 유지하고 응답 뒤 교체되는지 단언합니다.

### 반증 검증 사유

explorer-ui.rs:516-519 invalidate_project 는 slot.page=None 으로 지우고, remote-surfaces.rs:646-648 은 page 가 None 이면 그리지 않습니다. tests/explorer-ui.rs:202-218(인용 경로는 src 가 아니라 tests)이 fs_changed 뒤 page().is_none() 을 정상으로 단언합니다. 따라서 fs:changed 마다 응답이 올 때까지 탐색기가 비어 깜빡입니다. 다만 '실패하면 새로고침 전까지 빈 채로 남는다'는 과장입니다. 실패 응답(447)과 invoke 실패(failed 435)가 requested_rows 를 지우므로, 다음 프레임의 begin(354-357)이 Rows 를 다시 요청합니다.
