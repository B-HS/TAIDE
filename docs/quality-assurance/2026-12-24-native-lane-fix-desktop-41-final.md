# fix-desktop-41 final: 초안 복원, 닫기 뒤 초점, 커서 드러내기, 끌기 스크롤

> 작성일: 2026-12-25 · lane `fix-desktop-41` 1/1 · 기준 커밋 `1c9b2c2d`
> 전문: `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-41-final.md`. 약어 `APP` = `native/taide-native-app/src`, `UI` = `native/taide-native-ui/src`, `MON` = `node_modules/monaco-editor/esm/vs`.
> 시나리오: `TAIDE-lanes/parity/lanes/fix-desktop-41/scenarios/{before,after}-*.json`, 캡처: 같은 폴더의 `r/{before,after}-<이름>/shots`(저장소 밖). `before-*`는 고치기 전 빌드, `after-*`는 고친 빌드입니다.

## 0. id별 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| documents-1 | fixed | 새 파일 `APP/draft-homes.rs`, `UI/document_admission.rs`, `APP/domains/editor.rs`, `APP/persistence.rs`, `APP/file_sync.rs`, `crates/taide-runtime/src/file_actions.rs` | `missing_draft_adoption`의 `…정의_미리보기로_먼저_읽은_파일의_탭을…`, `…디스크가_바뀐_파일의_초안을_충돌_안내와…`, `…미리보기에서_고친_글로…`, UI `document_admission` `디스크에서_먼저_읽은_문서에도…`, `guarded_file_save` |
| documents-3 | fixed | 위와 `APP/tabs.rs`, `APP/domains/shell.rs` | `…겹치는_두_프로젝트에서…`, `…고치고_있는_글을_초안으로_덮지_않고…`, `…상위_프로젝트에서_고쳐_저장해도…`, `…종료할_때…`, `…뒤쪽_탭을_닫을_때_묻고…`, `…저장하고_닫으려_하면…` |
| documents-2, workspace-1 | fixed | `APP/tab-focus.rs` `mount`, `UI/ui-dialog.rs` `restore_origin` | `tab_focus`의 `…닫기_질문에_답해…`(저장·저장 안 함 × 편집기·터미널), `…취소하면…`, `…경로로_열기로…` |
| language-7 | fixed | `UI/shell.rs`(`problems-editor` 자식 Ui를 늘 만듦) | `tab_focus`의 `…문제_패널을_여닫아도…`(⇧⌘M·⌘J × 본문·찾기·터미널, 스크롤) |
| language-8 | fixed | `UI/editor-locations.rs` `paint_chrome` | UI `editor-locations`의 `참조_peek의_빈_곳을_누르고_끌어도…`(목록, 제목 줄) |
| editorKeys-16, settings-8 | fixed | `UI/editor-geometry.rs` `RevealViewport::scroll_top`, `UI/editor_surface.rs` | UI `editor-reveal`의 `화살표로_옮긴_커서는…`, `입력한_글도_아래에…`, 실제 App `editor_cursor`의 `…고정_줄과_가로_막대에_가리지_않게…` |
| editorKeys-17 | fixed | `UI/editor_surface.rs`, `UI/editor-scroll.rs` `by_cursor_key` | `움직이지_않는_커서_키도…` |
| editorKeys-18 | fixed | `UI/editor_surface.rs` `revealed_targets`·`revealed_columns` | `드러낼_범위가_한_줄이면…` |
| editorKeys-19 | fixed | `UI/editor-geometry.rs` `scroll_x_revealing` | `줄_앞으로_돌아온_커서는…` |
| editorKeys-21 | fixed | 위 두 파일(`has_many_cursors`) | `여러_커서가_한_화면에…` |
| editorKeys-22 | fixed | `UI/editor-pointer.rs` `PointerReveal`, `UI/editor_surface.rs` | `누른_자리의_커서는…` |
| editorKeys-15 | fixed | `UI/editor-pointer.rs` `Outside`, `UI/editor_surface.rs` | `본문이나_줄_번호를…`, `처음과_끝에_닿은_끌기는…`, `긴_줄을_좌우_밖으로…`, `상자_선택을…`, `끄는_동안_고정_줄이…`, 실제 App `…아래_밖으로_끌면…` |
| seen-1 미리보기로 먼저 읽은 파일의 이름을 바꾸거나 옮기면 복원하지 않은 초안이 디스크 내용으로 덮어써짐(데이터 손실) | fixed | `APP/workspace_rename.rs` `moved_draft`, `APP/explorer_move.rs`, `APP/explorer_source_missing.rs` | `missing_draft_adoption`의 `…이름을_바꿔도…` 2개 |
| seen-2 ⌘A가 화면을 파일 끝으로 옮김(원본은 그대로 둠, `coreCommands.js` SelectAll) | fixed | `UI/editor_surface.rs`, `by_select_all` | `움직이지_않는_커서_키도…` |
| seen-3 줄 번호나 첫 줄에서 끌기를 시작하면 고정 줄이 누른 자리를 덮는 순간 끌기가 끊김 | fixed | `UI/editor_surface.rs` `is_dragging` | `끄는_동안_고정_줄이…` |

## 1. 초안(documents-1·3)

원본은 탭마다 자기 프로젝트의 초안 목록을 읽고(`fileMirrorsQueryOptions(projectId)`), 살아 있는 모델이 디스크와 같으면 초안을 복원하고 다르면 그 글을 이어받습니다(`old-taide/src/widgets/editor-pane/editor-draft-sync.ts` 110, `use-editor-file-persistence.ts`). native는 초안을 파일의 주인 프로젝트(가장 안쪽 루트) 하나에서만 찾았고, 문서가 이미 있으면 초안을 보지 않았습니다.

지금의 규칙은 `DraftHomes` 하나에 있습니다.

| 상황 | 하는 일 |
| --- | --- |
| 탭을 처음 보일 때 문서가 없음 | 그 탭의 프로젝트 초안을 복원하고 안내(예전과 같음) |
| 문서가 있고 고치지 않음 | 디스크 내용을 새로 읽고 초안을 넣음. 디스크가 더 새것이면 충돌 안내 |
| 문서가 있고 다른 곳에서 고침 | 그 글을 보이고 이 프로젝트의 초안은 디스크에 둠. 문서가 깨끗해지면(저장, 디스크 보기) 복원하고 충돌 안내 |
| 초안 쓰기(0.5초, 창 닫기, 프로젝트 닫기, 종료) | 초안이 문서에 들어 있는 프로젝트에만 씀. 여럿이면 모두 씀 |
| 저장 | 위와 같은 프로젝트의 초안만 지움. 주인 프로젝트라도 복원하지 않은 초안은 남김 |
| 저장 안 됨 점 | 자기 초안이 남은 탭의 점은 지우지 않음 |
| 뒤쪽 탭 닫기 | 점이 있으면 묻고, 저장을 고르면 디스크의 초안을 저장 |
| 고친 글을 어느 초안에도 둘 수 없음(프로젝트 밖 파일, 미리보기에서 고쳤는데 옛 초안이 남아 있음) | 0.5초 초안은 쓰이지 않음(앱이 비정상 종료하면 그 글은 사라짐). 종료할 때 프로젝트 밖 파일과 같은 질문으로 물음. 프로젝트를 닫으면 묻지 않지만 버리지도 않고, 다시 열면 그대로 보이며 종료 질문에도 나옴(11절) |
| 프로젝트 닫기 | 닫는 프로젝트의 초안에 든 글만 메모리에서 버림. 그 밖의 저장하지 않은 글은 남김(11절) |

열려 있는 문서에 초안을 넣는 일은 부르는 쪽이 `PreparedDocument::restoring_open_document()`로 밝힌 때만 합니다. 이미 초안이 들어 있는 문서를 다시 열 때는 부르지 않으므로, 늦게 남은 초안 파일이 저장한 글을 덮지 않습니다(기존 검사 `tests/host.rs`의 live mirror 보호를 그대로 지킴).

덮어쓰기 길을 다시 찾은 결과입니다. 0.5초 초안, 보조 창 닫기, 프로젝트 닫기, 종료, 저장, 자동 저장, 디스크 보기, 이름 바꾸기, 옮기기, 닫기는 위 규칙을 지납니다. 초안이 고친 글로 덮어써지는 길은 6절의 삭제와 프로젝트 사이 옮기기가 남았고, 쓴 초안이 정리될 수 있는 길은 6절의 "주인 프로젝트에 탭이 없는 파일"이 남았습니다. 처음 문서에는 프로젝트 닫기에서 글이 사라지는 길을 빠뜨렸습니다(11절).

## 2. 드러내기와 끌기(editorKeys-*, settings-8)

- 세로는 `MON/editor/browser/viewParts/viewLines/viewLines.js` `_computeScrollTopToRevealRange`, 가로는 `_computeScrollLeftToReveal`을 옮겼습니다. 고정 줄이 켜져 있으면 위 5줄, 아래 4줄에 한 줄을 더하고(화면 절반까지), 꺼져 있으면 아래 한 줄만 둡니다. 가로는 왼쪽 30px, 오른쪽 15px입니다.
- 가운데 맞춤도 여유를 넣은 상자를 가운데에 둡니다. 고정 줄이 켜져 있으면 위 여유가 한 줄 더 커서 줄이 화면 가운데보다 반 줄 아래에 놓입니다(원본과 같음).
- 끌기 속도는 `MON/editor/browser/controller/dragScrolling.js`의 식 그대로입니다. 스크롤할 곳이 없거나 포인터가 안에 있거나 단추를 놓으면 다시 그리기를 요청하지 않습니다.
- 스크롤하는 동안 누른 자리가 움직이므로, 포인터가 움직이지 않은 프레임은 선택을 바꾸지 않습니다. 원본도 포인터 이동에만 선택을 바꿉니다.
- 확인한 다른 화면: 참조 미리보기(`after-xpeek`)와 diff(`after-xdiff`)에서 화살표와 끌기가 어색하지 않고, diff는 두 칸이 함께 움직였습니다.

## 3. 초점(documents-2, workspace-1, language-7, language-8)

- 대화상자는 답한 뒤에도 전환이 끝날 때까지 모달 층을 쥡니다. 그동안 요청한 초점은 egui가 지우는데 `TabFocus`는 받은 것으로 적었습니다. 이제 자기 층이 입력을 받을 수 있을 때까지 요청을 미룹니다.
- "경로로 열기"도 같은 원인이라 함께 고쳐졌습니다.
- `search-2`(팔레트로 명령을 실행한 뒤)는 원인이 다릅니다. 팔레트가 명령을 실행할 때 초점을 돌려주지 않기로 되어 있고(`UI/command-palette.rs` `close`) 원본도 같아 그대로 둡니다.
- 조건에 따라 부모 id가 바뀌는 자리는 문제 패널 하나였습니다. 사이드바, 나란히 놓은 화면, 칸 나누기, Markdown 미리보기 분할은 고정된 id를 써서 바꿀 것이 없었습니다(`UI/shell.rs` `child`, `APP/domains/editor.rs`의 `UiBuilder::id`).
- 미리보기 창은 창 전체를 덮는 받침이 누름을 받습니다. 분할선과 높이 조절을 누르면 초점은 그대로입니다.

## 4. 검사가 놓쳤던 이유

| 결함 | 이유 |
| --- | --- |
| documents-1·3 | 초안 검사가 모두 "문서가 아직 없는" 상태에서 시작했고, 겹치는 프로젝트의 검사가 없었습니다. |
| documents-2, workspace-1 | 탭 초점 검사가 깨끗한 탭만 닫아 대화상자의 닫힘 전환을 지나지 않았습니다. |
| language-7 | 여닫기 검사가 패널의 열림 상태만 보고 글자를 치지 않았습니다. |
| language-8 | 목록의 행만 누르고 행 아래 빈 곳을 누르지 않았습니다. |
| editorKeys-*, settings-8 | 드러내기 검사가 "보이는지"만 보고 고정 줄·가로 막대와 겹치는지는 보지 않았습니다. 끌기 검사는 편집기 안에서 끝났습니다. |

## 5. 실패 → 통과와 기대값 변경

고치기 전 실패를 실행해 확인했습니다: `missing_draft_adoption` 8개, `tab_focus` 3개, UI `editor-reveal` 11개, 이름 바꾸기 2개, 저장하고 닫기 1개, `끄는_동안_고정_줄이…` 1개. 고친 뒤 모두 통과합니다. `…취소하면…`은 고치기 전에도 통과하는 대조 검사입니다.

앞의 8개 가운데 `…정의_미리보기로_먼저_읽은…`과 `…미리보기에서_고친_글로…`는 처음에 검사 준비 코드도 틀려 있었습니다(미리보기 본문의 기대값, 미리보기 편집기의 초점). 준비 코드를 제품과 함께 고쳤으므로 이 두 검사의 고치기 전 실패는 결함의 근거가 아닙니다. 앞의 것은 드라이버 `before-d1a`가 근거이고, 뒤의 것은 고치기 전 실패를 따로 확인하지 못했습니다.

예외: language-8의 UI 검사와 실제 App `editor_cursor` 2개, `document_admission` 1개, `guarded_file_save`의 추가 단언은 제품을 고친 뒤 썼습니다. language-8의 고치기 전 실패는 드라이버 `before-l8`로만 확인했습니다.

| 바꾼 기대값 | 전 → 후 | 근거 |
| --- | --- | --- |
| UI `editor_surface` `REVEALED_VIEW`, `SCROLLED_COMPOSITION_TRACE`, 굵은 글꼴·gutter 검사 | 가로 여유 1px → 15px | `viewLines.js` 678 `revealHorizontalRightPadding` |
| UI `editor-display` `CARET_ROOM` | 1 → 15 | 위와 같음 |
| UI `editor_surface` page 이동 2개의 스크롤 | 한 줄 더 | `viewLines.js` 588-591(아래 한 줄) |
| 실제 App `editor_actions`의 줄 이동 가운데 맞춤 | 반 줄 | 위 5줄·아래 4줄의 상자를 가운데에 둠 |

API가 바뀌어 모양만 고친 검사: `tests/{persistence,save,disk,app-file}.rs`, `application-ipc-sync-tests.rs`, `peek-models-tests.rs`(`MirrorJob::projects`, `SaveTracked::drafts`, `CommittedDiskChoice::drafts`).

## 6. 원본과 다르게 둔 점과 남은 것

- 다른 곳에서 고친 글이 있으면 원본은 그 글로 이 프로젝트의 초안을 덮습니다. native는 메인 결정대로 초안을 남기고, 문서가 깨끗해지면 충돌 안내와 함께 복원합니다. 그래서 다른 프로젝트의 글을 저장한 직후 옛 초안이 나타날 수 있습니다.
- 그 상태에서 "저장"을 골라 탭을 닫으면 탭이 닫히지 않고 남은 초안을 보입니다. 원본에는 이 상태가 없습니다.
- 미리보기 목록의 빈 곳을 누르면 원본은 고른 행도 지웁니다. native는 초점만 옮기고 고른 행은 둡니다. 제목 줄의 빈 곳은 원본에서 초점이 사라지지만 native는 목록이 받습니다.
- 포인터로 옮긴 커서는 상자 선택까지 모두 여유 없이 드러냅니다. 원본의 상자 선택은 한 줄 여유를 둡니다.
- 남은 것: 겹치는 두 프로젝트에서 한쪽이 고친 파일을 탐색기에서 지우거나 다른 프로젝트로 옮기면, 다른 쪽의 복원하지 않은 초안이 고친 글로 바뀝니다(`APP/explorer_source_missing.rs` `preserve_drafts`, 지우기와 프로젝트 사이 옮기기는 어느 초안이 들어 있는지 받지 않음).
- 남은 것: 다른 프로젝트 안의 파일을 이 프로젝트의 탭에서만 열어 고치면(주인 프로젝트에는 그 파일의 탭이 없음) 초안의 집은 주인 프로젝트인데 거기에 탭이 없어 0.5초 초안이 쓰이지 않습니다. 정상 종료할 때 쓴 초안도 다음 실행에서 주인 프로젝트를 먼저 보이면 `mirror-sweep.rs`가 지울 수 있습니다. 기준 커밋도 같고, 뒤쪽은 코드로만 봤습니다. 그 파일을 주인 프로젝트에서 미리보기로 먼저 읽었다면 "초안에 들었다"는 기록이 남아, 두 프로젝트를 차례로 닫을 때 seen-4처럼 글이 사라질 수 있습니다(탭을 연 적이 있는 경우만 고침, 코드로만 봄, 기준 커밋도 같음).
- 남은 것: 프로젝트를 닫은 뒤 앱을 끝낼 때의 질문에서 "저장"을 고르면, 닫은 프로젝트 안의 파일은 열린 프로젝트 밖이라 저장이 거절되고 오류 알림 뒤 다시 묻습니다. 글은 남습니다. 취소하고 프로젝트를 다시 열면 이어서 저장할 수 있습니다. `taide` 명령으로 연 밖의 파일은 그대로 저장됩니다. 경계(`cli_opened_paths`)를 넓히는 일이라 고치지 않았습니다.
- 남은 것: 초안을 읽지 못한 탭(다른 곳에서 이미 읽은 문서)은 다시 읽어 보지 않습니다. 일시 오류여도 그 실행 동안은 디스크 내용과 저장 안 됨 점이 보이고, 초안은 디스크에 남아 다음 실행에서 다시 찾습니다.
- 남은 것: 겹치는 프로젝트에서 파일이 없어졌을 때의 초안 화면(`missing_draft.rs`)은 주인 프로젝트의 초안만 찾습니다. 다른 프로젝트의 초안 파일은 디스크에 남습니다.

## 7. 드라이버 확인

| 시나리오 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| d1a(재시작 → ⌥F12 → 탭 → 입력) | 초안이 `export coNEW nst…`로 덮어써짐 | 복원 안내, 점, `// DRAFT NEW export…` |
| d3a(하위 폴더 프로젝트 → 돌아감 → ⌘W) | 디스크 내용, 묻지 않고 닫힘 | `// N1 …`과 안내, 닫기 질문 |
| d2, d2t(닫기 질문 뒤 입력) | g·s, `echo HI`가 사라짐 | 모두 들어감 |
| l7, l7t, l7f(⇧⌘M·⌘J) | b·c, bb·cc, 찾기의 5와 Escape가 사라짐 | 모두 들어감 |
| l8(목록 빈 곳 → zz) | 본문이 `Uszz…`로 바뀜 | 본문 그대로 |
| e16, s8 | 59행이 고정 줄 뒤, 198행이 가로 막대 밑 | 고정 줄 아래 네 번째 줄, 막대 위 |
| e17 | ⌘↑ 뒤에도 151~188행 | 1~38행. ⌘A는 화면을 그대로 둠 |
| e18, e19 | 일치가 왼쪽 밖, 약 31px 밀림 | 왼쪽 30px 여유, 1px(원본 계산과 같음) |
| e21, e22 | 5행으로 튐, 커서가 왼쪽 밖 | 221~258행 그대로, 커서가 왼쪽 끝에 보임 |
| e15, e15g, e15r | 48행·47행·143열에서 멈춤 | 끝까지 스크롤하며 선택, 위로 끌면 1행까지 |
| close-1 → close-before, close-after(재시작 → ⌥F12 → 미리보기에 PEEK → Escape → 탭에 TAB → 레일의 프로젝트 닫기 → 최근 항목으로 다시 열기). 앞 칸은 리뷰 전 빌드 | PEEK와 TAB이 사라지고 지난 세션의 초안만 복원됨 | 두 글과 저장 안 됨 점이 그대로. 디스크의 지난 초안도 남음 |

## 8. 사용자 실기 항목

- 창 밖(다른 앱 위, 화면 가장자리)으로 끌 때의 자동 스크롤. 드라이버는 창 밖 이벤트를 흉내 냈을 뿐입니다. 끄는 중에 egui가 "포인터 없음"을 받으면 끌기가 끝나므로(11절), 창 가장자리를 넘을 때 선택이 끊기지 않는지도 봅니다.
- ⌘를 누른 채 이름에 올려 미리보기를 띄운 뒤 ⌘+클릭으로 여는 경로. 같은 응답(`Reply::PeekModels`)을 지나 코드로는 같지만 누르지 못했습니다.

## 9. 테스트 부채

| 항목 | 생략 이유 | 필요해지는 때 |
| --- | --- | --- |
| 부드러운 스크롤을 켠 채 먼 곳으로 갈 때의 가로 드러내기(아직 그리지 않은 줄이면 가로는 맞추지 않음, 예전과 같음) | 기본값이 꺼짐 | 기본값을 바꿀 때 |
| 겹치는 프로젝트와 보조 창을 함께 쓰는 초안 | 같은 함수(`draft_projects`)를 지남 | 보조 창 초안을 고칠 때 |

## 10. 검증

모두 `--locked --offline --target-dir …/targets/fix-desktop-41`을 붙였습니다. 이 표는 리뷰 반영 전의 실행이고, 반영한 뒤의 실행은 11.4절에 있습니다.

| 검사 | 결과 |
| --- | --- |
| UI `cargo test --features native-host,inspection`(필터 없음) | 41개 대상, 1627 통과, 실패 0 |
| 앱 `cargo test --lib`와 통합 검사(`explorer-delete` 제외, 휴지통 검사 3개 `--skip`), `--test-threads=2` | 66개 대상, 2061 통과(lib 1784), 실패 0 |
| 앱 lib `--features inspection -- sticky_definition` | 3 통과(기본 빌드에는 이 모듈이 없음) |
| `crates/taide-runtime` `cargo test` | 실패 0 |
| UI `cargo check --all-targets --features native-host,inspection`, 앱 `cargo check --all-targets`(기본, `inspection`) | 0 |
| UI·앱·runtime `cargo clippy --all-targets -- -D warnings`, `cargo fmt -- --check` | 0 |

통합 검사 첫 실행에서 `tests/host.rs` 1개가 실패했습니다. 열려 있는 문서에 언제나 초안을 넣게 한 것이 원인이라, 기대값을 바꾸지 않고 1절의 `restoring_open_document()`를 두어 고친 뒤 전체를 다시 돌렸습니다.

## 11. 수정: 리뷰 반영(2026-12-25)

### 11.1 차단 항목

둘 다 실제 결함이었습니다. 원인은 `APP/domains/editor.rs` `release_project_documents` 한 곳입니다. 닫는 프로젝트에 속한 문서를 모두 놓으면서, 저장하지 않은 글이 그 프로젝트의 초안에 들어 있는지 보지 않고 버렸습니다.

| 항목 | 판정 | 고친 것 | 실제 App 검사(`missing_draft_adoption`) |
| --- | --- | --- | --- |
| 프로젝트 밖 파일의 글이 프로젝트를 닫을 때 사라짐(이 lane이 만든 회귀) | fixed | 문서를 버리기 전에 `draft_projects(document)`에 닫는 프로젝트가 있는지 봅니다. 없으면 문서를 남깁니다. 그래서 `forget_project`는 문서를 다 처리한 뒤에 부릅니다 | `…프로젝트_밖_파일에_친_글을_레일에서_…` |
| 옛 초안이 디스크에 남아 있어 초안에 둘 수 없는 글이 프로젝트를 닫을 때 사라짐 | fixed | 위와 같음 | `…어느_초안에도_둘_수_없는_글을_…` |

`has_project` 조건은 남겼습니다. 겹치는 프로젝트를 닫을 때 닫힌 탭의 view를 떼고 깨끗한 문서를 놓는 데 필요하고, 저장하지 않은 문서는 위 조건이 지킵니다.

같은 원인을 더 찾은 결과입니다.

| id | 판정 | 내용 |
| --- | --- | --- |
| seen-4 | partial(미리보기로만 읽은 경우는 6절에 남음) | 파일의 주인 프로젝트에서 탭을 닫고 다른 프로젝트의 탭에서 고치면, 주인 프로젝트에 탭이 없어 초안이 쓰이지 않는데도 "초안에 들었다"는 기록이 남았습니다. 두 프로젝트를 차례로 닫으면 글이 사라졌습니다. 프로젝트의 마지막 탭이 닫히면 그 기록을 지웁니다(`release_tab`, `DraftHomes::forget_tabs`). 검사 `…주인_프로젝트에_탭이_없어_…` |

### 11.2 비차단 항목

| 항목 | 판정 | 내용 |
| --- | --- | --- |
| 초안을 읽지 못한 탭을 닫을 수 없음 | fixed | `tab_document`가 이런 탭도 "디스크의 초안"으로 답합니다. 닫을 때 묻고, 저장이 안 되면 탭과 초안 파일을 남기고, 저장 안 함이면 닫습니다. 검사 `…초안을_읽지_못한_탭을_…`. 일시 오류를 다시 읽지 않는 것은 6절에 남겼습니다 |
| 초안에 둘 수 없는 글은 0.5초 초안이 없음 | 문서 수정 | 1절 표에 적었습니다. 동작은 그대로입니다(옛 초안을 덮지 않는다는 메인 결정의 결과) |
| 포인터 자리가 없는 프레임 뒤에 한꺼번에 스크롤할 수 있음 | refuted | 포인터가 사라진 프레임에 egui가 끌기를 끝냅니다(`native/vendor/egui-input/src/interaction.rs` `latest_pos().is_none()`이면 `potential_drag_id`를 비움). 임시 UI 검사로 끄는 중 `PointerGone` 뒤 30프레임을 쉬고 같은 자리로 돌아오게 했더니 스크롤은 0이었습니다. 검사는 지웠습니다 |
| 내부 항목의 새 `///` 주석 | fixed | 이 lane이 private·`pub(crate)` 항목과 그 필드에 단 주석을 지웠습니다. 공개 API의 것과, 전부터 있던 주석을 고친 것은 두었습니다 |

### 11.3 실패 → 통과, 놓쳤던 이유

- 고치기 전에 새 검사 4개가 모두 실패했습니다. 세 개는 닫은 뒤 본문이 `None`이었고, 읽지 못한 초안은 닫기 질문이 뜨지 않았습니다. 리뷰가 제안한 고침만 넣은 상태에서도 seen-4의 검사는 두 번째 닫기에서 실패했습니다.
- 앞의 검사들은 탭 닫기와 종료만 보았고, 저장하지 않은 글이 있는 채 프로젝트를 닫았다가 다시 여는 순서가 없었습니다. 레일 닫기의 기존 검사는 초안이 있는 새 파일만 봤습니다.
- 처음에는 "초안 파일이 디스크에 있는지"로 판단했다가 되돌렸습니다. 레일을 거치지 않고 닫힌 프로젝트의 문서를 비우는 기존 검사 `ipc_sync_tests::…앱_밖에서_닫힌_…`가 실패했고, 기대값을 바꾸는 대신 기록이 틀리게 남는 원인(seen-4)을 고쳤습니다.
- 기존 기대값은 바꾸지 않았습니다. 레일 검사의 `choose_rail_menu`와 `write_recent`는 다른 검사에서 쓰도록 공개 범위만 넓혔습니다.

### 11.4 검증

| 검사 | 결과 |
| --- | --- |
| 앱 lib `missing_draft tab_focus document_lifecycle lifecycle_parity tab_boundary tab_menu view_toggle_shortcut editor_cursor editor_keys find_tests project_state project_rail ipc_sync external_open exit_tests`(휴지통 검사 3개 `--skip`, `--test-threads=2`) | 160 통과, 실패 0 |
| 앱 lib `view_state terminal_agent preview navigation_history layout_autosave file_loading peek auxiliary_window explorer context_menu editor_actions draft mirror`(위와 같음) | 412 통과, 실패 0 |
| 앱 통합 `persistence`, `save`, `disk`, `app-file`, `host` | 20 통과, 실패 0 |
| UI `cargo test --features native-host,inspection`(필터 없음) | 1627 통과, 실패 0 |
| 앱·UI `cargo clippy --all-targets -- -D warnings`(UI는 `native-host,inspection`), `cargo fmt -- --check` | 0 |
| 드라이버 빌드, `close-1`·`close-before`·`close-after` | 7절 |

앱 lib 전체는 리뷰 반영 뒤에 다시 돌리지 않았습니다. 프로젝트 밖 파일의 닫기와 다시 열기는 드라이버로 누르지 않았고 실제 App 검사로만 봤습니다.
