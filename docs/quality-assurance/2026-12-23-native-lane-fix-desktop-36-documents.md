# fix-desktop-36 documents: 초점, 다시 읽은 파일의 커서, BOM, 경로 줄, 저장 안 됨 표시, 닫기 저장 실패

> 작성일: 2026-12-23 · lane `fix-desktop-36` 2/2 · 기준 커밋 `d3a3d6e0`에 1/2 묶음(lifecycle)의 미커밋 변경을 더한 상태
> 원본: `/Users/hyunseokbyun/development/TAIDE-lanes/old-taide`(v0.3.0). 약어 `APP` = `native/taide-native-app/src`, `ED` = `native/taide-native-editor/src`.
> 전문: `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-36-documents.md`. 시나리오와 캡처: `TAIDE-lanes/parity/lanes/fix-desktop-36/{scenarios,shots}`(저장소 밖, `before-*`·`before2-*`는 고치기 전, `after-*`·`final-*`는 고친 뒤).

## 1. id별 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| editorFiles-1 | fixed | 새 파일 `APP/tab-focus.rs`, `APP/application.rs`(`follow` 호출), `APP/domains/editor.rs` `takes_keyboard`·`finish_editor_region`·`discard_editor_region` | 새 파일 `APP/application-tab-focus-tests.rs`의 `…눌러_돌아와도_편집기에…`, `…닫아_편집기로_돌아와도…`(탭 종류 7개씩) |
| terminal-4 | fixed | 위와 `APP/domains/terminal_agent.rs`, `APP/terminal_surface.rs` `is_ended` | `…돌아와도_터미널에…`(탭 종류 7개), `…닫은_터미널을_다시_열거나_끝난_셸을_다시_시작하면…` |
| settings-4 | fixed | 위와 같음 | 위의 Welcome 경우 |
| editorFiles-2 | fixed | `ED/view.rs` `kept_positions`, `ED/folding.rs` `kept_folds`, `ED/store.rs` `keep_positions`, `APP/editor-view-state.rs` `follow_replacement` | `ED/tests/disk.rs` 3개, `…커서와_스크롤을_같은_줄과_열에_둔다`, `…위쪽_줄이_길게_바뀌어도_보던_첫_줄을…` |
| editorFiles-3, preview-6 | fixed | `ED/document.rs`(`editable_text`·`file_text`·`has_byte_order_mark`), `ED/store.rs`, 저장·초안을 쓰는 앱 파일 9개(3.3절) | `ED/tests/disk.rs` 3개, `실제_app은_bom을_…`(LF·CRLF), `tests/tabs.rs` 1개, `tests/lsp-workspace-worker.rs` 단언 |
| editorFiles-4, settings-6, language3-5 | fixed | `APP/domains/explorer_search.rs` `paint_breadcrumbs` | `실제_app은_파일_탭에만_경로_줄을_…` |
| editorFiles-8 | fixed | `APP/domains/editor.rs` `show_mounted_document` | `실제_app은_저장하지_않은_파일을_다른_칸에_더_열면_…` |
| editorFiles-9 | fixed | `APP/domains/editor.rs` `abandon_tab_close`·`abandon_document_close`·`abandon_unsaved_close` | `실제_app은_탭을_닫으며_저장이_실패하면_…` |
| seen-1 BOM이 있는 파일의 첫 줄 검색 결과가 한 칸 밀리고 `^`로 찾지 못함 | fixed | `crates/taide-search/src/service.rs` | `bom이_있는_파일의_첫_줄은_…` |
| seen-2 덮인 화면(팔레트·대화상자)에서 탭이 바뀌면 초점 요청이 사라짐 | fixed | `APP/tab-focus.rs` `mount` | `실제_app은_팔레트를_쓰는_동안_…` |
| seen-3 왼쪽 칸의 경로 줄이나 이름 바꾸기 입력에 초점이 있으면 키보드로 칸을 옮기거나 탭을 다시 열어도 오른쪽 칸에 입력되지 않음 | fixed | `APP/domains/explorer_search.rs` `apply_breadcrumbs`, `APP/domains/editor.rs` `show_mounted_document` | `실제_app은_왼쪽_칸에_입력하다가_…` 2개 |

실제 앱 경로: `main.rs` → `NativeApplication` → `ui`(`TabFocus::follow`) → `NativeShell::show` → `tab_content` → `show_mounted_document`·`show_terminal_tab`.

## 2. 원본 동작

| 항목 | 원본 | 근거 |
| --- | --- | --- |
| 초점 | 활성 탭만 그리므로 다른 종류의 탭에서 돌아오면 새로 mount되고, 그 칸이 초점 칸이면 한 번 `focus()` | `pane-node-view.tsx` 178-208, `code-editor.tsx` 360-374, `terminal-view.tsx` 331 |
| 다시 읽기 | `saveViewState()` → `setValue` → `restoreViewState`. 커서는 줄·열, 스크롤은 첫 줄과 그 줄의 어긋난 양, 접힘은 줄과 내용 checksum으로 되돌림 | `model-registry.ts` 202-214 |
| BOM | 모델을 만들 때 떼고 `getValue()`(preserveBOM 없음)로 저장해 **파일에서 BOM이 없어짐** | `pieceTreeTextBufferBuilder.js` 70-73, `use-editor-file-persistence.ts` 404-412 |
| 경로 줄 | `BreadcrumbsBar`는 파일 탭의 `EditorPane`에만 있음 | `editor-pane.tsx` 534 |
| 저장 안 됨 | 이미 고친 본문을 이어받는 탭도 `setTabDirty(true)` | `use-editor-file-persistence.ts` 320-324 |
| 닫기 저장 | `setPendingClose(null)`을 먼저 부르고, 저장이 실패·거절되거나 저장할 곳 고르기를 취소하면 탭을 그대로 둠 | `use-request-close-tab.tsx` 150-161 |

## 3. 정한 규칙

### 3.1 초점(`TabFocus`)

설정과 미리보기가 그릴 때마다 `self.focused`를 비우던 코드를 지우고 한 자리로 모았습니다.

| 상황 | 동작 |
| --- | --- |
| 초점 칸에 보이는 탭이 바뀜(탭 누르기, ⌃Tab, ⌘W, ⌃\`, ⌘⇧T, 칸·프로젝트 이동) | 앞 탭의 기록을 지우고, 새 탭의 편집기·터미널이 나타날 때 한 번 초점을 줌. 앞 칸의 터미널·찾기 입력·이름 바꾸기 입력·경로 줄이 초점을 쥐고 있어도 가져옴(11절) |
| 다른 칸의 찾기 입력 등을 직접 눌러 그 칸이 초점 칸이 됨 | 누른 입력이 초점을 유지함 |
| 같은 탭의 내용이 바뀜(끝난 셸 → 다시 시작, 미리보기 → 편집기, 읽기 실패 → 본문) | 편집기·터미널이 다시 나타날 때 한 번 줌 |
| 보이는 탭이 그대로임 | 주지 않음. 사이드바 입력, 다른 칸의 찾기 입력이 초점을 유지함 |
| 팔레트·대화상자가 덮고 있음 | 기다렸다가 닫힌 뒤 줌 |
| 탭이 먼저 보이고 파일이 늦게 열렸는데 칸 밖의 글자 입력란(사이드바 검색 등)을 쓰고 있음 | 빼앗지 않음 |

### 3.2 다시 읽은 파일

- 커서와 여러 커서는 같은 줄과 UTF-16 열에 남습니다. 줄이 없어졌으면 파일 끝, 줄이 짧아졌으면 줄 끝으로 가고 겹친 커서는 합칩니다.
- 접힘은 숨긴 줄의 내용이 같은 줄 번호에 그대로 있을 때만 남습니다.
- 스크롤은 보던 첫 줄에 맞춥니다. 위쪽 줄의 줄바꿈 높이나 접힘이 달라져도 같은 줄이 보입니다.
- 디스크 보기, 초안 복원, 설정 파일을 정리된 내용으로 바꿀 때도 같은 함수를 지납니다.

### 3.3 BOM

- 본문(`Rope`)에는 넣지 않고 `DocumentMetadata.has_byte_order_mark`에 표시합니다. 파일에 쓰는 내용은 `file_text()`가 만들며 두 번 붙이지 않습니다.
- 표시는 항상 마지막으로 본 디스크를 따릅니다. 사용자가 편집기에서 BOM을 바꿀 길이 없기 때문입니다.
- 쓰는 길을 모두 바꿨습니다: 저장(`file_sync.rs`), 다른 이름으로 저장(`save.rs`), 새 파일 저장(`untitled.rs`), 초안(`persistence.rs`, 종료 초안 `domains/editor.rs`), 이름 바꾸기·이동(`workspace_rename.rs`·`explorer_move.rs`·`explorer_source_missing.rs`), 열지 않은 파일의 언어 서버 편집(`lsp_workspace_worker.rs`), Git 충돌 해결(`git-editor.rs`), 연 적 없는 탭의 초안 저장(`tabs.rs`).
- 초안 파일에도 BOM을 둡니다. 원본 파일이 지워진 뒤 초안을 저장해도 BOM이 남습니다. 형식은 그대로이고 v0.3.0은 초안을 `setValue`로 넣으면서 BOM을 뗍니다(코드로 확인, v0.3.0을 실행하지는 않음).

### 3.4 닫기에서 저장

저장을 고른 뒤 성공이 아닌 모든 결과(쓰기 실패, 읽기 전용, 저장할 곳 고르기 취소, 다른 저장이 진행 중)는 질문을 닫고 탭과 변경을 남깁니다. 여러 탭 닫기도 같으며 하나도 닫지 않습니다. 저장하는 동안 본문이 또 바뀐 경우만 다시 묻습니다(전과 같음).

## 4. 검사가 놓쳤던 이유

- 초점: 이 lane이 본 기존 검사는 `request_focus`로 본문에 초점을 직접 넣거나 본문을 누른 뒤 입력했습니다(예: `…option_as_alt를_원하고…`는 탭을 바꾼 뒤 터미널 본문을 누름). 다른 탭에서 돌아와 누르지 않고 입력하는 검사는 없었습니다(이름과 관련 파일만 훑었고 전수 조사는 하지 않음).
- 다시 읽기: `clean_file_갱신은_…`은 글이 짧아지는 경우만 봐서 byte로 자르는 것과 줄·열을 지키는 것을 구분하지 못했습니다.
- BOM: 본문·저장 검사의 표본에 BOM이 있는 파일이 없었습니다.
- 경로 줄: 파일 탭의 모양만 봤습니다.
- 저장 안 됨: 새 칸에 처음 여는 길(`OpenFileToSide`)은 파일 읽기 응답이 표시를 보내 정상이었고, 이미 읽은 파일을 여는 길은 보지 않았습니다.
- 닫기: 저장 실패 뒤 본문과 초안만 보고 질문이 닫히는지는 보지 않았습니다.

## 5. 원본과 다르게 둔 점

| 다른 점 | 이유 |
| --- | --- |
| 저장해도 BOM이 파일에 남음 | 메인 결정의 "맨 앞에 되돌려 둡니다". 원본은 저장하면 BOM을 없앱니다. 결정문에는 "원본이 지키는지 확인하고 그대로 맞춥니다"도 있어 두 문장이 갈리므로, 파일 내용을 말없이 바꾸지 않는 쪽을 골랐습니다. 원본처럼 없애려면 `file_text`가 표시를 보지 않게 하면 됩니다 |
| 같은 파일을 보는 모든 칸의 커서가 남음 | 원본은 다시 읽기를 처리한 칸 하나만 되돌리고 나머지는 1행 1열로 갑니다 |
| 칸을 옮기기만 해도 그 칸의 편집기가 초점을 받음 | 기존 native 동작을 유지했습니다. 원본은 탭이 바뀔 때만 줍니다 |
| 늦게 열린 파일이 칸 밖의 쓰고 있는 글자 입력란의 초점을 빼앗지 않음 | 메인 결정. 원본은 빼앗습니다. 다른 칸 안의 입력은 원본처럼 가져옵니다 |
| BOM이 있는 마크다운의 미리보기가 처음부터 제목으로 보임 | 원본은 문서를 고치기 전까지 `#` 글로 보입니다(결함) |
| 검색 결과의 첫 줄 열이 BOM을 빼고 셈 | 원본은 한 칸 밀립니다(결함). 본문에서 BOM을 떼면서 native도 밀리게 되므로 함께 고쳤습니다 |

## 6. 실패 → 통과

| 검사 | 고치기 전 |
| --- | --- |
| `ED/tests/disk.rs` 새 검사 4개(다시 읽기 3, BOM 1) | 4개 모두 실패 |
| 앱: BOM, 다시 읽기 커서, 경로 줄, 닫기 저장 실패, 편집기 돌아오기·닫기, 터미널 돌아오기, 팔레트 | 8개 모두 찾던 이유로 실패 |
| 앱: 줄바꿈이 있는 다시 읽기의 첫 줄 | 48행이 20행으로 밀려 실패, `follow_replacement` 뒤 통과 |
| `taide-search` BOM | 첫 줄을 찾지 못해 실패 |

고치기 전 실패의 증거가 되지 못하는 것:

- 저장 안 됨 표시 검사는 첫 판이 고치기 전 코드에서 통과했습니다(4절). 재현되는 길로 바꾼 것은 고친 뒤입니다. 고치기 전 모습은 드라이버 캡처 `before-panes2-two`입니다.
- 닫은 터미널·다시 시작 검사와 사이드바 검사는 첫 실패가 검사 순서 문제였습니다. 터미널 다시 열기와 다시 시작의 고치기 전 모습은 `before-term-reopen`·`before-term-restart`입니다. 사이드바와 다른 칸의 찾기 입력은 새 규칙이 초점을 빼앗지 않는지 지키는 검사입니다.
- `draft_file_text`, `file_text`, 언어 서버 편집의 BOM 단언은 고친 뒤에 처음 돌렸습니다.

기대값을 고친 기존 검사는 없습니다. `editor-view-state-tests.rs`는 구조체 필드가 바뀌어 입력 한 줄만 고쳤고 단언은 그대로입니다.

## 7. 검증

| 명령(공통 `--locked --offline --target-dir` 생략) | 결과 |
| --- | --- |
| `taide-native-editor` 전체 검사 | 504 통과, 0 실패 |
| `taide-native-ui` 전체 검사(`--features native-host,inspection`, 필터 없음) | 1478 통과, 0 실패 |
| `taide-search` 전체 검사 | 59 통과, 0 실패 |
| 앱 `--lib -- --test-threads=2 focus editor terminal breadcrumb draft close preview settings git save untitled mirror explorer workspace search`(휴지통 3개 제외) | 1086 통과, 0 실패 |
| 앱 `--lib -- --test-threads=2 startup auxiliary commands view_state shell ide markdown css html json typescript rename … string_audit … document_lifecycle` | 743 통과, 0 실패 |
| 앱 통합 검사 14개(`tabs` `lsp-workspace-worker` `save` `untitled` `missing_draft` `persistence` `disk` `app-file` `host` `terminal-host` 등, 휴지통 1개 제외) | 105 통과, 0 실패 |
| 앱 `--features inspection --lib -- sticky_definition emmet` | 20 통과, 0 실패 |
| `cargo check --all-targets`: 편집기, UI(`native-host,inspection`), 앱(기본과 `inspection`) | 종료 코드 0 |
| `cargo clippy --all-targets -- -D warnings`: 편집기, 앱, `taide-search` | 종료 코드 0 |
| `cargo fmt -- --check`: 편집기, UI, 앱, `taide-search` | 종료 코드 0 |

새 앱 검사 묶음은 마지막 상태에서 세 번 더 돌려 매번 18개가 통과했습니다. UI crate는 이 묶음에서 고치지 않았습니다.

## 8. 드라이버로 다시 눌러 본 결과

| 시나리오 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| `focus` diff ⌘W, Welcome, binary ⌘W, ⌃Tab 왕복 뒤 바로 입력 | "1alpha"(D·W·B·T가 모두 사라짐) | "1DWBTalpha" |
| `term` diff에서 ⌃\`, Welcome, ⌘W 뒤 ⌘⇧T, 다시 시작 | 네 경우 모두 입력이 사라지고 첫 경우는 Enter가 diff를 엶 | 네 경우 모두 `echo` 결과가 나옴 |
| `reload` 200행 3열에서 앞에 20줄 삽입 | 210행 12열 | 200행 3열, 이어 친 @가 200행 3열 뒤에 들어감 |
| `bom` A 입력 뒤 저장(LF·CRLF) | `41 ef bb bf 66 …`, 마크다운 제목에 색 없음 | `ef bb bf 41 66 …`, 제목 색이 있고 → 한 번에 2열 |
| `bom-preview` BOM이 있는 마크다운의 미리보기 | 점검의 `verify-bom-prev`("# BOM 제목" 글) | 처음부터 제목으로 보임 |
| `crumb` 새 파일, settings.json | "활성 파일 없음" 줄 | 줄이 없고 본문이 탭 바로 아래에서 시작 |
| `panes2` 고친 파일을 다른 칸에 더 열기 | 새 탭에 ✕ | 두 탭 모두 노란 점 |
| `fail` 닫기 → 저장 실패 | 알림 뒤에도 질문이 남음 | 질문이 닫히고 알림, 탭·변경이 남음 |

- `reload`의 고치기 전 도착 위치는 점검 기록(205행 7열)과 다릅니다. 끼운 글의 길이가 다르기 때문이고 원인은 같습니다.
- `fail`은 점검의 `chmod` 대신 여는 동안 파일을 바이너리로 바꿔 실패시켰습니다.
- 첫 `before-reload-*`는 캡처를 기다리는 스크립트가 중간에 멈춰 파일이 바뀌지 않은 실행이라 쓰지 않습니다. `before2-reload-*`를 봅니다. `before-panes-*`도 빠른 열기가 이미 열린 탭으로 옮겨 가 재현되지 않은 실행입니다.

## 9. 사용자 실기

1. 터미널을 쓰다가 Git 패널에서 변경 파일을 눌러 diff를 보고 ⌃\`로 돌아와 바로 한글을 입력합니다. 첫 글자부터 조합되는지 봅니다(드라이버는 입력기를 쓰지 않음).
2. 보조 창에서도 Welcome이나 diff를 거쳐 파일과 터미널로 돌아와 바로 입력합니다.

## 10. 남은 범위와 테스트 부채

- Git diff와 Claude diff는 가상 문서라 BOM을 떼지 않았습니다. 첫 줄 앞에 보이지 않는 글자 표시가 나올 수 있습니다. 변경 구간의 열을 host가 BOM이 든 글로 계산하므로 `APP/domains/git.rs`의 양쪽 글과 함께 떼야 합니다. 이 lane의 파일이 아니라 메인에 넘깁니다.
- 설정 파일·프롬프트 탭은 원본처럼 BOM을 떼고 저장할 때 되돌리지 않습니다.
- 편집 중인 파일이 디스크에서 바이너리로 바뀐 뒤 저장하면 알림이 영어 내부 문장(`native save target is read-only`)으로 나옵니다. 전부터 있던 것이고 맞는 키를 정하지 않아 그대로 두었습니다.
- 보조 창의 초점은 창마다 상태를 따로 두지만 전용 검사는 없습니다. 기존 보조 창 검사는 모두 통과합니다. 보조 창의 탭 처리를 고칠 때 더합니다.
- 저장할 곳 고르기를 취소했을 때 질문이 닫히는 것은 전용 검사가 없습니다. 같은 함수를 저장 실패 검사가 지납니다.
- 위쪽 접힘이 펴질 때의 스크롤은 줄바꿈 검사와 같은 길이라 따로 검사하지 않았습니다.

## 11. 수정(2026-12-24, 리뷰 반영)

### 11.1 왼쪽 칸이 초점을 쥐면 오른쪽 칸이 받지 못하던 회귀(editorFiles-1, terminal-4, settings-4, 차단)

리뷰가 맞았습니다. `mount`는 누구든 초점 기록(`holder`)이 있으면 양보했는데, 먼저 그려지는 왼쪽 칸의 터미널과 찾기 입력은 매 프레임 자기 기록을 다시 썼습니다. 그래서 `follow`가 비운 기록이 바로 채워지고 새 초점 칸은 끝내 초점을 받지 못했습니다. 사용자가 친 글자와 Enter가 왼쪽 셸에서 실행될 수 있었습니다. 고치기 전 드라이버 캡처에서 그대로 재현됩니다.

- `TabFocus`에 `is_awaited`를 더했습니다. 보이는 탭이 바뀐 뒤 처음 나타나는 편집기·터미널은 다른 칸의 기록을 무시하고 초점을 가져옵니다. 실제로 받은 뒤에는 다른 칸의 기록을 존중합니다.
- 새로 보이는 탭의 입력을 직접 눌러 이미 기록이 그 탭이면 가져오지 않습니다. 기존 검사 `…다른_칸의_찾기_입력을_누르면_…`이 그대로 지킵니다.

### 11.2 같은 원인의 다른 자리(seen-3)

- 경로 줄은 초점이 있는 동안 매 프레임 자기 칸을 초점 칸으로 되돌렸습니다. 새로 초점을 얻은 프레임에만 요청합니다. 기준 커밋에도 있던 동작입니다.
- 이름 바꾸기, AI 편집, peek 같은 편집기 안의 입력은 초점 기록을 남기지 않아, 늦게 열리는 오른쪽 파일이 "칸 밖의 입력"으로 보고 양보했습니다. 찾기 입력과 같이 기록을 남깁니다. 검사는 이름 바꾸기 입력만 했습니다.

### 11.3 실패 → 통과

두 검사는 왼쪽 칸의 입력 네 가지(터미널, 찾기, 이름 바꾸기, 경로 줄)를 실제 키와 누름으로 만들고, 오른쪽 칸 본문에 글자가 들어갔는지 봅니다.

| 검사(`application-tab-focus-tests.rs`) | 고치기 전에 글자를 잃은 입력 |
| --- | --- |
| `실제_app은_왼쪽_칸에_입력하다가_닫은_탭을_오른쪽_칸에_다시_열면_바로_입력된다`(⌘⇧T) | 터미널, 찾기, 경로 줄. 이름 바꾸기는 11.1절과 경로 줄만 고친 상태에서 실패 |
| `실제_app은_왼쪽_칸에_입력하다가_키보드로_오른쪽_칸에_옮겨도_바로_입력된다`(⌘K ⌘→, 터미널은 명령 팔레트) | 찾기, 경로 줄. 터미널은 고치기 전에도 통과. 이름 바꾸기는 나중에 더했고 11.1절 수정만으로 통과 |

앞의 검사들이 놓친 이유: 새 초점 검사는 칸이 하나이거나, 칸이 둘이면 마우스로 누르는 경우만 봤습니다.

### 11.4 seen-1, seen-2의 근거 보강

- seen-1(BOM 검색): 실제 App 검사 `실제_app의_검색은_bom이_있는_파일의_첫_줄을_줄_머리로_찾아_…`를 더했습니다. ⌘⇧F, 정규식 단추, `^needle`, Enter, 결과 누르기를 지나 커서가 첫 글자 앞에 있는지 봅니다. 고친 뒤에 쓴 검사라 고치기 전 실패는 `taide-search`의 검사로만 확인했습니다.
- seen-2(팔레트): 드라이버로 확인했습니다. 다만 파일이 팔레트가 열리기 전에 이미 나타났을 수 있어, 덮인 동안 바뀌는 순서는 실제 App 검사가 보장합니다.

### 11.5 드라이버

`before-pane-*`는 이번 수정 전의 실행 파일로, `final-pane-*`는 마지막 코드로 찍었습니다. `after-seen-*`는 11.1절과 경로 줄을 고친 뒤, 이름 바꾸기 입력을 고치기 전의 실행 파일입니다.

| 시나리오 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| `pane-term` 왼쪽 터미널에서 ⌘⇧T 뒤 "R1 " | 셸 프롬프트에 들어감 | 오른쪽 README.md 첫 줄에 들어감 |
| `pane-find` 왼쪽 찾기 입력에서 ⌘K ⌘→ 뒤 "M1 " | 왼쪽 찾기 입력이 "zzM1"이 됨 | 오른쪽 파일에 들어감 |
| `pane-crumb`(`pane-find` 시나리오의 뒷부분) 왼쪽 경로 줄에서 ⌘K ⌘→ 뒤 "C1 " | 초점 칸이 왼쪽으로 돌아오고 글자가 사라짐 | 오른쪽 파일에 들어감 |
| `pane-rename` 왼쪽 이름 바꾸기 입력에서 ⌘⇧T 뒤 "// N1 " | 찍지 않음 | 오른쪽 lib.ts에 들어감 |
| `after-seen-bomsearch` 정규식 `^needle f` | 찍지 않음 | 1행에서 한 건, 누르면 1행 1열 |
| `after-seen-palette` 파일을 누르자마자 ⌘⇧P, Escape 뒤 입력 | 찍지 않음 | 본문에 들어감 |

### 11.6 검증과 남은 것

검사 실행 결과는 lifecycle QA 10.5절과 같습니다(같은 실행).

- 오른쪽 파일이 읽히는 몇 프레임 사이에 사용자가 다시 왼쪽 칸의 찾기 입력을 누르면, 왼쪽으로 돌아온 초점이 입력이 아니라 본문에 갈 수 있습니다. 코드로만 본 경우이고 재현하지 않았습니다.
- 다른 칸의 AI 편집 입력과 peek 본문을 마우스로 누르는 경우는 같은 함수를 지나지만 전용 검사가 없습니다. 이 입력들의 초점 처리를 고칠 때 더합니다.
- 보조 창은 전용 검사가 없습니다(10절).
