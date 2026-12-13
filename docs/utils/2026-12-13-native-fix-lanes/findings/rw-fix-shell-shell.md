# rw-fix-shell / shell: 원격 셸

> 2026-12-13 검토(`docs/quality-assurance/2026-12-13-native-cheap-model-range-review.json`)에서 이 묶음에 배정한 finding 13건의 전문입니다. `bun docs/utils/2026-12-13-native-fix-lane-plan.ts`가 만든 파일이므로 직접 고치지 않습니다.
> 줄 번호는 검토 시점(3b5fdeef) 기준입니다.
## shell-2 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/shell.rs:537`
- 제목: 경로로 열기 대화상자가 제출 뒤 finish를 받지 못해 성공해도 닫히지 않고 확인 버튼이 영구 비활성

### 근거

shell.rs:534-538 `if let Some(path) = self.open_path.show(context, locale) { self.open_project(actions, path); }`, 326-328 `send(actions, Command::OpenProject(path));` 결과를 버립니다. UI open-path-dialog.rs:123-127은 제출 시 `self.is_pending = true; return Some(trimmed)`, 63행 `can_confirm = ... && !self.is_pending`, 41-46 `finish`만 is_pending을 풀고 성공 시 닫습니다. remote-web 전체에서 `open_path.finish` 호출은 0건입니다(grep). C2 QA 2.2절은 "실패하면 dialog를 유지합니다(전송 실패 시 `finish(false)`)"라고 적었지만 코드에 없습니다.

### 실패 시나리오

경로를 입력하고 '프로젝트 열기'를 누름 → project_open이 성공해 프로젝트가 열려도 대화상자는 그대로 떠 있고 확인 버튼은 비활성으로 고정됩니다. 서버가 거부하거나 전송이 실패해도 같은 상태라 경로를 고쳐 다시 제출할 수 없고, 취소 후 다시 열어야만 복구됩니다. 원본 open-project-by-path-dialog.tsx는 성공 시 닫고 실패 시 재시도를 허용합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

전송 실패 시 즉시 `open_path.finish(false)`, project_open seq를 추적해 응답 성공 시 `finish(true)`, 거부 시 `finish(false)`를 호출합니다.

### 확인 명령 제안

remote-web lib에 `State::show_dialogs`로 경로 제출 후 `open_path.is_open()`과 재제출 가능 여부를 보는 검사 추가: cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --lib -- shell_tests

### 반증 검증 사유

shell.rs:534-538은 open_path.show 결과로 open_project만 호출하고, send 결과(326-328)를 버립니다. open-path-dialog.rs:124-127은 제출 시 is_pending=true로 두고, 63행 can_confirm이 !is_pending을 요구하며 풀 수 있는 곳은 finish(41-46)뿐입니다. remote-web 전체에 open_path.finish 호출이 없습니다(grep). 성공해도 대화상자가 안 닫히고 확인 버튼이 비활성으로 남으며, C2 QA 29행이 적은 finish(false) 처리도 코드에 없습니다. 취소(119행)로 닫을 수 있고 프로젝트 자체는 열리므로 high에서 medium으로 낮춥니다.

## shell-3 (confirmed, medium, spec-deviation)

- 위치: `native/taide-remote-web/src/remote-domains/shell.rs:622`
- 제목: 닫기 확인의 Don't Save가 dirty 해제와 hot-exit mirror 정리를 하지 않아 버린 편집이 되살아남

### 근거

shell.rs:615-633 Discard는 `Task::Close(prepared) => closed.push(prepared.tab.id)` 뒤 `layout_close_tab`만 보냅니다(prepared.discard는 쓰이지 않음). 서버 remote-layout.rs:115-133 close 경로에 mirror 정리가 없습니다. 클라이언트는 탭이 비활성이 되면 mirror-writes.rs:360-369 `if entry.active && !is_active && entry.revision.is_some() ... { entry.due = Some(now); }`로 남은 편집을 오히려 즉시 mirror에 씁니다. 원본 use-request-close-tab.tsx 50-51·138·165행은 Don't save 때 `setTabDirtyAsync({dirty:false})`로 먼저 깨끗이 표시하고, layout.query.ts 292행 → tab-path-change.ts:154-156 `deps.clearMirror({ projectId, path })`로 mirror를 지웁니다. 데스크톱 native는 editor.rs `release_tab`에서 `closed.discarded`일 때 mirror를 승인 revision으로 정리합니다. C2 QA에는 이 차이가 없습니다.

### 실패 시나리오

파일을 수정하고 탭 닫기 → '저장 안 함' → 같은 파일을 다시 열면 restore_mirrors(browser-editor.rs:1064-1073)가 서버 mirror를 복원해 버린 편집이 dirty 초안으로 다시 나타납니다. 또 ⌘⇧T(ReopenClosed, 원격 지원 명령)로 되살린 탭은 dirty 점을 달고 돌아옵니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

Discard 시 dirty 탭마다 `layout_set_dirty {dirty:false}`를 먼저 보내고, 닫힌 파일 경로가 다른 탭에 없으면 mirror 정리(queue_disk_mirror_clear 또는 서버 clear 명령)와 로컬 mirror_writes 폐기를 함께 수행합니다.

### 확인 명령 제안

원격 통합 검사: dirty 파일 탭 Discard 후 `file_list_mirrors`(또는 해당 mirror 조회 명령)에 경로가 남는지, 재오픈 시 문서 dirty 여부 확인. cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection

### 반증 검증 사유

shell.rs:615-622에서 Discard 경로가 Task::Close(prepared)의 prepared.tab.id만 쓰고 prepared.discard를 쓰지 않으며, 633행 close_tab(layout_close_tab)만 보냅니다. 서버 close 경로(remote-layout.rs:115-133, reconcile_closed_tab은 ClaudeDiff만 처리, store.rs:211)에도 mirror 정리가 없습니다. 클라이언트는 mirror-writes.rs:360-366 retain_active에서 비활성 탭의 남은 편집을 오히려 즉시 쓰게 하고, 편집 중 디바운스로 이미 mirror에 쓰였을 수도 있습니다. 재오픈 시 browser-editor.rs:1064-1073 restore_mirrors가 복원하므로 버린 편집이 되살아납니다. C2 QA에 이 차이는 기록돼 있지 않습니다(51-54행은 Save 미지원만 적음).

## shell-4 (confirmed, medium, regression)

- 위치: `native/taide-remote-web/src/remote-domains/shell.rs:291`
- 제목: 닫기 확인이 서버 snapshot의 tab.dirty만 보고 로컬 문서 dirty를 확인하지 않음

### 근거

shell.rs:282-292·294-306은 `snapshot.layouts`의 Tab을 그대로 `Batch::new`에 넘기고, tab-close-batch.rs:48-54가 `tab.dirty`만으로 확인 여부를 정합니다. 원격의 tab.dirty는 dirty.rs `observe` → flush `layout_set_dirty` → 서버 `layout:changed` 이벤트 → `layout_get` 응답을 거쳐야 갱신됩니다. 데스크톱은 editor.rs:4801·4815-4833 `is_dirty_close_tab`으로 로컬 문서 `doc.dirty`를 먼저 봅니다. 또 연결 끊김 때 dirty.rs:143-150이 in-flight 갱신을 `failure=Closed`로 표시하고 이를 푸는 `retry_dirty`(browser-editor.rs:1084)는 호출처가 없어, 서버 dirty가 끝내 false로 남을 수 있습니다.

### 실패 시나리오

파일에 입력한 직후(왕복 2회 이내) 탭 X를 누르거나, 입력 도중 잠깐 끊겼다 재연결된 뒤 탭을 닫으면 → 확인 대화상자 없이 layout_close_tab이 바로 나갑니다. 사용자는 저장 여부를 묻는 질문을 받지 못합니다(내용은 shell-3의 mirror flush로만 우연히 남음).

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

RemoteActions에 탭별 로컬 dirty 조회를 추가해 Batch 생성 전에 tab.dirty를 로컬 상태로 덮어쓰고(데스크톱 request_close_tabs와 같은 방식), 재연결 후 dirty 실패를 retry합니다.

### 확인 명령 제안

원격 lib 검사: 로컬 문서는 dirty, snapshot tab.dirty=false 상태에서 request_close_tab → show_close_batch가 바로 layout_close_tab을 보내는지 확인

### 반증 검증 사유

shell.rs:282-306이 snapshot.layouts의 서버 Tab을 그대로 Batch::new에 넘기고, tab-close-batch.rs:48-54가 tab.dirty만으로 확인 대상을 정합니다. 원격 tab.dirty는 dirty.rs observe → layout_set_dirty → layout:changed → layout_get 왕복 뒤에야 갱신됩니다. dirty.rs:143-150 disconnected가 Closed 실패를 기록하고, 이를 푸는 retry_dirty(browser-editor.rs:1084)는 호출처가 없으며(grep), observe(60-66)는 값이 같으면 failure를 지우지 않습니다. 입력 직후나 끊김 뒤에 확인 없이 닫힐 수 있습니다. 다만 창이 좁은 경쟁 조건이라 영향 범위는 제한적입니다.

## shell-6 (confirmed, medium, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/commands.rs:300`
- 제목: 키맵 route가 ResolveChord를 처리하지 않아 chord 단축키(zen, 키바인딩 편집기)가 원격에서 동작하지 않음

### 근거

commands.rs:299-306 `|decision| { if let Decision::Dispatch(id) = decision { dispatched.push(id.clone()); true } else { false } }`. chord 두 번째 키는 keymap.rs:775-787에서 `Decision::ResolveChord(entry.id.clone())`로 나옵니다. keymap-defaults.json:142-163에서 원격 지원 Run인 `open-keybindings-editor`(⌘K ⌘S)와 `toggle-zen-mode`(⌘K Z)는 chord입니다. 데스크톱 terminal_surface.rs:1100-1108은 `Dispatch(id) | ResolveChord(id)`를 함께 실행하고 `EnterChord | NoMatch => true`로 소비합니다. C4 QA 2.3절은 키맵 dispatch가 지원 Run을 실행한다고 적었고 이 제약은 기록하지 않았습니다.

### 실패 시나리오

원격에서 ⌘K 다음 Z를 누름 → keymap이 ResolveChord("toggle-zen-mode")를 냈지만 handler가 false를 돌려 실행되지 않습니다. ⌘K ⌘S도 키바인딩 편집기를 열지 않습니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

handler에서 `Decision::Dispatch(id) | Decision::ResolveChord(id)`를 dispatch로 모으고, EnterChord·NoMatch는 true로 소비합니다.

### 확인 명령 제안

remote-web lib 검사: commands::State::route_keymap에 ⌘K, Z 키 이벤트 두 개를 넣고 session_set_window_chrome invoke가 나가는지 확인

### 반증 검증 사유

commands.rs:299-306 핸들러는 Decision::Dispatch만 수집하고 그 외에는 false를 돌려줍니다. keymap.rs:775-787은 chord 두 번째 키에서 Decision::ResolveChord(id)를 반환합니다. keymap-defaults.json:143-162에서 open-keybindings-editor(Mod+K, Mod+S)와 toggle-zen-mode(Mod+K, Z)는 chord이고 둘 다 is_supported(commands.rs:334-346)에 속합니다. 따라서 원격에서 chord 단축키는 실행되지 않습니다.

## shell-10 (confirmed, low, correctness)

- 위치: `native/taide-remote-web/src/shell.rs:316`
- 제목: 새 프로젝트의 layout이 올 때까지 snapshot을 None으로 만들어 원격 화면 전체가 비고, layout_get 실패 시 복구되지 않음

### 근거

shell.rs:274-280은 project_list 응답에서 새 프로젝트의 Layout 읽기만 dirty로 넣고, 306-318 `if projects.iter().any(|project| !self.layouts.contains_key(&project.id)) { self.snapshot = None; return; }`. web-entry.rs:73-75 `let Some(snapshot) = ... else { return None; };`이므로 그 동안 셸·대화상자·팔레트가 모두 그려지지 않습니다. 실패는 `failures`에 기록되지만 읽는 곳이 없습니다(grep). 이 코드는 BASE 이전부터 있었지만, C1·C2가 연결한 project_open·project_group_open·project_open_in_slot 경로가 매번 이 상태를 만듭니다.

### 실패 시나리오

경로로 열기·최근 프로젝트·그룹 열기로 새 프로젝트를 열면 → project_list 응답과 layout_get 응답 사이(최소 1 왕복) 화면 전체가 빈 캔버스로 깜빡입니다. 그 layout_get이 거부되면 다른 layout:changed 이벤트가 오기 전까지 화면이 계속 빕니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

layout이 아직 없는 프로젝트는 snapshot에서 잠시 빼거나 이전 snapshot을 유지하고, layout 읽기 실패는 재시도 대상으로 둡니다.

### 확인 명령 제안

remote-web lib 검사: ShellState에 projects 응답(새 프로젝트 포함)을 넣은 직후 snapshot()이 None이 되는지 확인

### 반증 검증 사유

shell.rs:306-318 rebuild_snapshot은 layout이 없는 프로젝트가 하나라도 있으면 snapshot=None으로 둡니다. apply(Read::Projects)(274-279)가 새 프로젝트의 Layout 읽기를 dirty로 넣고, web-entry.rs:73-75는 snapshot이 None이면 아무것도 그리지 않습니다. 그 사이에는 화면이 비고, layout_get이 실패하면 failures(216)에만 기록되고 재시도가 없어 계속 비어 있습니다. 코드는 BASE 이전부터 있었고 평소에는 왕복 한 번 동안의 깜빡임이라 low로 조정합니다.

## shell-11 (confirmed, low, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/shell.rs:208`
- 제목: 시스템 사용량 3초 폴링이 repaint 예약 없이 프레임에 기대어 유휴 시 멈춤

### 근거

shell.rs:208-214는 `prepare_usage`가 호출될 때(프레임이 그려질 때)만 `now - last >= USAGE_POLL_SECONDS`를 검사해 요청합니다. remote-web 전체에 이 폴링용 `request_repaint_after` 호출이 없습니다(grep 결과는 editor.rs:1743 AI 디바운스뿐). 브라우저 canvas는 입력이나 WS 수신(canvas.rs:127-141 wake) 때만 다시 그립니다.

### 실패 시나리오

원격 페이지를 열어 두고 입력이 없으면(포커스된 캐럿이 없을 때) → 응답 한 번 뒤 다음 프레임이 오지 않아 상태바 CPU/RAM 수치가 갱신되지 않습니다. C3 QA의 '3초마다 갱신'은 다른 이유로 repaint가 일어날 때만 성립합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

폴링 후 `context.request_repaint_after(Duration::from_secs(3))`를 예약합니다.

### 확인 명령 제안

브라우저 실기(D11): 입력 없이 30초 두고 system_usage_get 요청 간격을 네트워크 탭에서 확인

### 반증 검증 사유

shell.rs:208-214 폴링은 prepare_usage가 호출되는 프레임에서만 시간을 비교합니다. remote-web 전체에서 request_repaint_after는 editor.rs:1743(AI 디바운스)뿐이고(grep), canvas.rs:127-141은 이벤트 wake 때만 repaint합니다. 응답 도착 후 프레임에서는 3초가 안 지났으므로 요청이 나가지 않고, 다른 repaint 원인이 없으면 갱신이 멈춥니다. 캐럿 점멸 등 다른 repaint가 있으면 완화되므로 실제 영향은 브라우저에서 확인이 필요하지만 예약 누락 자체는 코드로 확인됩니다.

## shell-12 (confirmed, low, spec-deviation)

- 위치: `native/taide-remote-web/src/remote-domains/shell.rs:213`
- 제목: 상세 대화상자가 열린 동안 상태바 요약 폴링이 멈춤

### 근거

shell.rs:213 `actions.request_system_usage(self.detail_open);` → browser-editor.rs:2879-2884에서 detail_open이면 `system_usage_breakdown`만 보내고 `system_usage_get`은 보내지 않습니다. 원본은 상태바 query(systemUsageGet 3초)와 모달 query(breakdown, enabled: open)가 독립입니다(C3 QA 1절 근거 표).

### 실패 시나리오

상태바 사용량을 눌러 상세 대화상자를 열어 둔 동안 → 상태바의 CPU/RAM 요약은 마지막 값에 고정됩니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

detail_open일 때는 get과 breakdown을 둘 다 요청합니다.

### 확인 명령 제안

remote-web 검사: detail_open 상태에서 prepare_usage를 3초 간격으로 두 번 호출하고 invoke 명령 이름 목록 확인

### 반증 검증 사유

shell.rs:213 request_system_usage(self.detail_open)가 browser-editor.rs:2879-2884에서 breakdown이면 system_usage_breakdown만 보내고 system_usage_get은 보내지 않습니다. 상세 대화상자가 열린 동안 상태바 요약 폴링이 멈춥니다.

## shell-13 (uncertain, low, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/commands.rs:290`
- 제목: 키맵이 처리한 키 이벤트를 입력에서 제거하지 않아 포커스된 위젯이 같은 키를 다시 처리할 수 있음

### 근거

commands.rs:286-311은 `events: &[egui::Event]`를 읽기만 하고 `let _ = self.keymap.route(...)`로 결과를 버립니다(web-entry.rs:100-107은 `&mut RawInput`을 받지만 넘기지 않음). 데스크톱 terminal_surface.rs:2905-2928은 `Ok(true) => ()`, `Ok(false) => remaining.push(event)` 후 `input.events = remaining`으로 처리된 이벤트를 제거합니다.

### 실패 시나리오

파일 탭에 포커스가 있을 때 Ctrl+Tab(탭 순환)이나 ⌘K(chord 시작) 같은 키를 누르면 → 키맵 처리와 별개로 같은 이벤트가 편집기/텍스트 위젯에도 전달되어, 위젯이 이 키를 처리하면 이중 동작이 됩니다(예: 편집기가 Tab을 받는 경우 문자 삽입).

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

route 결과가 true인 이벤트를 RawInput.events에서 제거합니다.

### 확인 명령 제안

브라우저 실기: 파일 편집 중 Ctrl+Tab 후 문서 revision/dirty 변화 확인

### 반증 검증 사유

commands.rs:286-311이 이벤트를 읽기만 하고 제거하지 않으며, remote-surfaces.rs:202-211 route_keymap은 &RawInput을 받아 events를 그대로 둡니다. 데스크톱의 제거 처리와 다른 점은 맞습니다. 다만 포커스된 편집기가 같은 키를 실제로 이중 처리하는지는 정적으로 확인하지 못했습니다(keymap.rs:286-302의 프레임별 decisions 캐시가 중복을 일부 흡수할 수 있음). 확인 명령은 cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --lib 에 편집기 탭 포커스에서 Ctrl+Tab과 Mod+K를 넣는 검사를 추가해 문서 revision 변화를 보는 것입니다.

## shell-14 (confirmed, low, spec-deviation)

- 위치: `native/taide-remote-web/src/remote-domains/shell.rs:291`
- 제목: 고정 탭 닫기 요청이 안내 없이 무시됨

### 근거

shell.rs:291 `self.close_batch = Batch::new(vec![tab]);` → tab-close-batch.rs:40-47이 pinned를 걸러 None을 돌려줘 아무 일도 없습니다. 데스크톱 editor.rs:4792-4800은 `crate::toast::pinned_close_blocked(...)` toast를 띄웁니다. UI 탭 메뉴(shell.rs:2822-2824)는 고정 탭에도 '닫기'를 보여 줍니다.

### 실패 시나리오

원격에서 고정 탭의 우클릭 메뉴 '닫기'를 누름 → 아무 반응도 없습니다(데스크톱은 고정 탭은 닫을 수 없다는 toast).

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

단일 요청에서 탭이 pinned이면 데스크톱과 같은 toast 문구를 띄웁니다.

### 확인 명령 제안

remote-web 검사: pinned 탭으로 request_close_tab 후 toast 호출 여부 확인

### 반증 검증 사유

shell.rs:291에서 Batch::new가 pinned 탭을 걸러(tab-close-batch.rs:43) 빈 목록이면 None을 돌려주고 close_batch=None이 되며 안내가 없습니다. 데스크톱은 domains/editor.rs:4793에서 crate::toast::pinned_close_blocked toast를 띄웁니다. UI 탭 메뉴가 고정 탭에도 닫기를 보여 주는 점은 검토자 인용을 그대로 받아들였고, 코드로 무반응은 확인됩니다.

## shell-15 (uncertain, low, correctness)

- 위치: `native/taide-remote-web/src/remote-domains/shell.rs:305`
- 제목: 진행 중인 닫기 확인 batch를 새 요청이 덮어씀

### 근거

shell.rs:291·305는 기존 `close_batch`가 있어도 무조건 교체합니다. 데스크톱 editor.rs:4772-4774·4836-4838은 `if self.editor_state.pending_tab_close.is_some() { return; }`로 새 요청을 무시합니다.

### 실패 시나리오

dirty 탭 A의 확인 대화상자가 떠 있는 동안 다른 경로(탭 메뉴 '저장된 탭 닫기' 등)로 RequestCloseTabs가 들어오면 → A의 확인이 사라지고 새 batch가 실행되어, 사용자가 답하지 않은 질문이 조용히 취소됩니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

close_batch가 Some이면 새 요청을 무시합니다.

### 확인 명령 제안

remote-web 검사: dirty 탭 batch가 있는 상태에서 request_close_tabs 호출 후 close_batch 유지 여부 확인

### 반증 검증 사유

shell.rs:291과 305는 기존 close_batch를 무조건 덮어쓰고, 데스크톱 domains/editor.rs:4772과 4836은 pending_tab_close가 있으면 early return합니다. 코드 차이는 맞습니다. 그러나 확인 대화상자가 modal이라 그 사이에 다른 RequestCloseTabs가 들어오는 경로(탭 메뉴 클릭이나 키보드)가 실제로 가능한지는 정적으로 확인하지 못했습니다. Run::CloseTab은 commands.rs:196에서 무동작입니다. modal 상태에서 intent가 생성되는지 확인하는 remote-web 검사로 판정할 수 있습니다.

## shell-16 (confirmed, low, spec-deviation)

- 위치: `native/taide-remote-web/src/remote-domains/shell.rs:271`
- 제목: 환영 화면 단축키와 팔레트 단축키 표시가 사용자 keymap override를 무시

### 근거

shell.rs:267-276 `self.shortcuts.rows(None, locale, is_mac)`, commands.rs:100 `keymap_overrides: None`. 반면 키 입력은 remote-surfaces.rs:203 `self.actions.keymap_overrides()`로 override를 적용합니다(browser-editor.rs:2524-2530).

### 실패 시나리오

사용자가 설정에서 quick-open을 다른 키로 바꾼 경우 → 실제로는 새 키로 동작하지만 환영 화면과 팔레트 목록에는 기본 단축키가 표시됩니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

prepare_shortcuts와 Scope.keymap_overrides에 actions.keymap_overrides()를 넘깁니다.

### 확인 명령 제안

remote-web 검사: overrides가 있는 상태에서 prepare_shortcuts 결과 라벨 확인

### 반증 검증 사유

shell.rs:271 shortcuts.rows(None, ...)와 commands.rs:101 keymap_overrides: None은 사용자 override를 반영하지 않습니다. 반면 키 입력 라우팅은 remote-surfaces.rs:203이 actions.keymap_overrides()를 적용하므로 표시와 동작이 어긋납니다.

## shell-17 (confirmed, low, unwired)

- 위치: `native/taide-remote-web/src/remote-domains/shell.rs:314`
- 제목: 19개 명령 중 일부 State 메서드는 검사에서만 호출되고 응답도 소비되지 않음

### 근거

`app_info`(314), `project`(318), `active_project`(322), `open_tab_in_split`(424), `system_usage`(432), `system_usage_breakdown`(436)과 `create_group`/`rename_group`/`set_group_color` State 메서드는 remote-web 제품 코드에서 호출처가 없습니다(grep 결과는 shell_tests뿐). `send`(129-138)는 seq를 버리므로 app_get_info·project_get·project_get_active 응답은 어디에도 쓰이지 않습니다. 기능표 remote-shell-1은 19개를 'State 메서드·top-level intent를 같은 표로 연결했습니다'라고 적었습니다(C1 QA 4절은 일부만 '명령 계약만 준비'로 기록).

### 실패 시나리오

`shell_state_메서드는_19개_명령을_보낸다` 검사가 통과해도, 실제 화면에서 app_get_info·project_get·project_get_active·layout_open_tab_in_split은 한 번도 호출되지 않으며 호출되어도 결과가 버려집니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

사용처가 생길 때까지 제품 경로 미연결로 문서에 명시하거나, 응답을 소비하는 상태와 함께 연결합니다.

### 확인 명령 제안

rg -n "app_info\(|active_project\(|open_tab_in_split\(" native/taide-remote-web/src

### 반증 검증 사유

remote-web 제품 코드에서 app_info, active_project, project, open_tab_in_split, create_group, rename_group, set_group_color State 메서드의 호출처는 shell.rs 테스트(939-967)뿐입니다(grep). system_usage와 system_usage_breakdown 메서드도 제품 호출이 없고 실제 폴링은 request_system_usage가 따로 보냅니다. send는 seq를 버려 응답을 소비하지 않습니다. 기능표 remote-shell-1(partial, 788행)의 '연결했습니다' 표현은 과합니다. C1 QA 102-106행은 명령 계약만 준비했다고 적어 일부는 문서화돼 있습니다.

## shell-18 (confirmed, low, weak-test)

- 위치: `native/taide-remote-web/src/remote-domains/shell.rs:1025`
- 제목: 명령 표·제출 검사가 서버 인자 타입과 대조하지 않고, '원본 순서' 검사에 두 축 동시 변경 사례가 없음

### 근거

shell.rs:792-927은 손으로 쓴 json!을 구현의 json!과 비교할 뿐 서버 쪽 역직렬화(remote-projects.rs·remote-layout.rs의 `arg!`)를 거치지 않습니다. `OpenTabInSplit`은 양쪽 모두 `json!({"request": request})`라 동어반복입니다. 같은 방식의 remote-surfaces 표 검사가 shell-1의 잘못된 kind를 기대값으로 고정했습니다. 1025-1111 `그룹과_표시_제출은_바뀐_축만_원본_순서로_보낸다`는 rename만, color만, 무변경 사례만 있어 rename→setColor 순서를 실제로 검증하지 않는데 C1 QA 3.2절은 '수정의 rename→setColor'를 확인했다고 적었습니다.

### 실패 시나리오

인자 이름이나 enum 직렬화 형태가 서버 타입과 어긋나도(shell-1처럼) 검사는 통과합니다. rename과 setColor 순서가 뒤바뀌어도 검사는 통과합니다.

### 수정 제안(검토자 의견, 원본과 다르면 원본을 따름)

기대 인자를 서버 측 타입으로 역직렬화해 검증하고, 두 축 동시 변경 사례를 추가합니다.

### 확인 명령 제안

cargo test --manifest-path native/taide-remote-web/Cargo.toml --features inspection --lib -- shell_tests (이름과 색을 함께 바꾸는 사례, 각 인자를 서버 타입 OpenProjectInSlotRequest·TabKind 등으로 from_value 하는 단언 추가)

### 반증 검증 사유

shell.rs:1025-1111 검사는 rename만, color만, 무변경만 따로 검증하고 이름과 색을 함께 바꾸는 사례가 없습니다. 그런데 C1 QA 84행은 이 검사가 '수정의 rename→setColor'를 확인한다고 적었습니다. 명령 표 검사는 손으로 쓴 json!을 구현과 비교할 뿐 서버 타입으로 역직렬화하지 않으며, remote-surfaces-tests.rs:237의 "welcome" 기대값이 shell-1 결함을 고정한 것이 그 증거입니다.
