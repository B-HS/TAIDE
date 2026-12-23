# fix-desktop-37 keys: 편집기의 키 입력

> 작성일: 2026-12-24 · lane `fix-desktop-37` 1/2 · 기준 커밋 `b358a756`
> 경로 약어 `UI` = `native/taide-native-ui/src`, `APP` = `native/taide-native-app/src`, `ED` = `native/taide-native-editor/src`, `MON` = `node_modules/monaco-editor/esm/vs/editor`(0.56).
> 전문: `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-37-keys.md`. 시나리오와 캡처: `TAIDE-lanes/parity/lanes/fix-desktop-37/{scenarios,shots}`의 `keys-before-*`(고치기 전)와 `keys-after-*`(고친 뒤).

## 1. id별 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| editorKeys-1 | fixed(기준 커밋에서 이미 고쳐져 있어 다시 눌러 확인) | 제품 코드 변경 없음. 고친 곳은 `fix-desktop-33` find의 seen-1(`APP/domains/editor.rs`) | 앱 `실제_app은_찾기_창이_열린_채_본문에서_누른_찾기_키를_모두_실행한다`(새 검사), 기존 `…escape로_닫고_alt_enter로_…` |
| editorKeys-2 | fixed | `UI/editor-find.rs` | 앱 `실제_app에서_바꾸기를_열면_원본처럼_선택이_한_줄_안일_때만_…`, UI `본문에서_치환을_열면_원본처럼_…` |
| editorKeys-3 | fixed | `ED/auto-whitespace.rs`(새 파일) `store.rs` `editing.rs` `language-typing.rs` `line-commands.rs`, `UI/editor-find.rs` 외 4절 | 앱 `실제_app은_자동으로_넣은_들여쓰기만_남은_줄을_…`(Monaco와 비교하는 25가지) `실제_app에서_enter_뒤의_하나_바꾸기는_…`, UI `하나_바꾸기는_다른_줄의_자동_들여쓰기를_…`, editor `tests/auto-whitespace.rs` 6개 |
| editorKeys-4 | fixed(사용자 실기 남음) | `UI/editor_surface.rs` `editor-scroll.rs`, `ED/editing.rs` `language-typing.rs` | UI `맥의_컨트롤_커서_키는_원본_monaco와_같은_글과_커서를_만든다`(21가지) 외 3개, 앱 `실제_app에서_사용자가_지정한_컨트롤_키와_제안_목록의_…` |

실제 앱 경로: `main.rs` → `NativeApplication` → `AppSurfaces::show_mounted_document` → `NativeEditor::show_request_bounded` → `body_input` → `key_action`. 앱 검사와 드라이버가 이 경로를 지납니다.

## 2. editorKeys-1: 본문에서 누른 찾기 키

- 기준 커밋의 드라이버로 다시 눌러 보니 Escape, ⌥Enter, ⌘G, ⇧⌘G, ⌥⌘R, ⌘E, ⌘F가 모두 들었습니다(`keys-before-find-1`~`10`). finding은 그 앞 커밋을 점검한 결과입니다.
- 새 검사는 ⌘G, ⇧⌘G, ⇧⌘1, ⌥⌘Enter, ⌘E, ⌘F를 본문 초점에서 누릅니다. 처음부터 통과한 회귀 방지 검사입니다.
- `document_edits`에 넣은 명령이 같은 프레임에서 버려지는 다른 곳: 없습니다. `WindowPass`의 목록은 프레임을 시작할 때 `editor_state`에서 옮긴 것이고, 그리는 중에는 꺼내기만 합니다. 넣는 곳(`APP/domains/editor.rs` 1719, `APP/domains/commands.rs` 752)은 둘 다 다음 프레임에 남는 `editor_state.document_edits`입니다. `fold_commands`도 같습니다(같은 파일 1777).
- **원인은 다르지만 증상이 같은 곳이 하나 있습니다**: peek 안의 편집기입니다. 7절에 적었고 고치지 않았습니다.

## 3. editorKeys-2: ⌥⌘F의 초점

`MON/contrib/find/browser/findController.js` 823-855와 같은 규칙입니다. 선택이 비어 있지 않고 한 줄 안이면 검색어를 채우고 바꾸기 칸으로, 찾기 칸에 이미 초점이 있으면 바꾸기 칸으로, 그 밖에는 찾기 칸으로 갑니다.

## 4. editorKeys-3: 자동 들여쓰기 정리

### 규칙

`MON/common/model/textModel.js` 988-1053과 `pieceTreeTextBuffer.js` 236-301을 옮겼습니다.

- Enter, 줄 넣기(⌘Enter, ⇧⌘Enter), ⌃O, 빈 선택의 Tab이 넣은 공백만 남은 줄을 문서가 기억합니다. 다음 편집이 그 줄을 건드리지 않으면 같은 편집으로 비웁니다. 그 줄의 끝이나 처음에 줄바꿈을 넣는 편집은 건드린 것으로 치지 않습니다.
- 편집이 모든 커서의 줄에 닿을 때만 비웁니다. 자동 포맷이 커서에서 먼 곳만 고치면 남습니다.
- 비우는 것과 편집이 한 단계라 실행 취소 한 번으로 돌아옵니다. 실행 취소와 다시 실행 뒤에는 기억하지 않습니다.
- 사용자가 친 공백은 남습니다. 스페이스로 한 글자라도 더 친 줄은 기억에서 빠집니다.
- **Tab은 원본처럼 자동으로 넣은 공백으로 봅니다**(`cursorTypeEditOperations.js` 721-816의 `insertsAutoWhitespace`). 빈 줄에서 Tab만 누르고 떠나면 그 공백은 다음 편집에서 지워집니다.

### 문서 저장소에 둔 이유

원본도 모델이 합니다. 입력 함수에만 두면 붙여넣기, 줄 옮기기, 자동 완성, 찾아 바꾸기 뒤에는 공백이 남습니다. 그래서 `EditorStore`의 모든 편집이 지나는 `apply_transaction`에서 처리합니다. 저장 파일의 형식은 바뀌지 않습니다.

### 함께 고친 곳(묶음의 파일 밖)

편집 뒤의 자리를 직접 계산하던 곳은 위쪽 줄이 비워지면 자리가 밀립니다. 편집 전에 `trim_auto_whitespace`를 불러 맞췄습니다.

| 파일 | 내용 |
| --- | --- |
| `ED/snippet-insertion.rs` `snippet-session.rs` | 탭 자리와 선택 |
| `ED/change-journal.rs` | 공백 줄만 비운 변경을 표시. 스니펫 진행 중 앞 자리의 공백 줄이 비워져도 스니펫이 끝나지 않게 함 |
| `ED/inplace-replace.rs` | 바꾼 값을 표시하는 자리 |
| `APP/editor-colors.rs` | 색 선택기가 이어서 바꿀 자리 |
| `UI/editor-find.rs` `replace_one` | 하나 바꾸기가 다음 일치를 찾기 시작하는 자리. 첫 구현에서 빠졌고 리뷰에서 고쳤습니다(14절) |

## 5. editorKeys-4: macOS 커서 키

원본에서 되는 것은 Monaco가 mac 키로 등록한 것뿐입니다. 숨은 textarea의 기본 동작은 편집기의 커서에 닿지 않습니다(`selectionchange`를 따라가는 처리는 Chrome에서만 켜집니다, `textAreaEditContextInput.js` 367).

| 키 | 동작 | 근거(`MON/browser/coreCommands.js`) |
| --- | --- | --- |
| ⌃A, ⇧⌃A / ⌃E, ⇧⌃E | 문서 줄의 처음 / 끝. 들여쓰기 뒤나 감긴 행이 아님 | 820, 831 / 930, 941 |
| ⌃B ⌃F ⌃P ⌃N | 왼쪽, 오른쪽, 위, 아래 | 519, 550, 581, 645 |
| ⌃D, ⌃Delete / ⌃H, ⌃Backspace | 뒤 / 앞 글자 지우기 | 1643 / 1621 |
| ⌃O | 커서를 두고 뒤에서 줄 나누기 | 1566 |
| ⌃K ⌃T ⌃J | 앞서도 됨. 변경 없음 | `linesOperations.js` 694·752, `transpose.js` 22 |
| ⌘PageUp/Down | 커서를 두고 한 화면 스크롤 | 1143, 1214 |
| ⌃PageUp/Down | 커서를 두고 한 줄 스크롤 | 1120, 1191 |

- ⇧를 함께 누른 ⌃B ⌃F ⌃N ⌃P ⌃D ⌃H ⌃O는 원본에서도 아무 일이 없습니다.
- 단축키 설정이 먼저 키를 받으므로 사용자가 지정한 명령이 이깁니다. 제안 목록이 떠 있으면 ⌃N ⌃P는 목록을 움직입니다. ⌃Space는 그대로 제안을 엽니다.
- 읽기 전용 문서에서 ⌃O는 원본처럼 아무 안내 없이 무시합니다. ⌃D ⌃H는 Delete·Backspace처럼 읽기 전용 안내를 띄웁니다.
- 터미널 코드는 고치지 않았습니다. 이 키는 편집기 표면에만 있습니다.

## 6. 검사가 놓쳤던 이유

- editorKeys-1: 앞의 검사는 찾기 칸에 초점을 둔 채로만 키를 눌렀습니다.
- editorKeys-2: 한 줄 선택만 검사했습니다.
- editorKeys-3: Enter 검사가 모두 한 번만 눌렀습니다. 두 번째 편집에서 드러나는 결함입니다. 알고 있던 차이였지만 2026-10-06 QA 문서의 "다음 배치" 목록에만 남아 있었습니다.
- editorKeys-4: 2026-10-06 QA 문서에 "범위 밖"으로만 적혀 있었습니다.

이번 기대값은 손으로 쓰지 않고 실제 Monaco 0.56을 같은 키로 돌려 만들었습니다: `docs/utils/2026-12-23-native-editor-keys-reference.mjs` → `native/taide-native-app/tests/fixtures/editor-keys-reference.json`, `native/taide-native-ui/tests/fixtures/editor-keys-reference.json`. 단계마다 글과 모든 커서를 비교합니다.

## 7. 고치지 않고 넘기는 것

- **peek 안의 찾기 창**: 미리보기 본문에 초점이 있으면 Escape를 몇 번 눌러도 찾기 창도 peek도 닫히지 않고, ⌥⌘R도 듣지 않습니다. 기존 peek 검사에 임시로 키를 넣어 실제 App에서 확인했습니다(임시 코드는 지웠습니다). `APP/editor-locations.rs`의 키 처리(2075행 부근)가 `editor_find_widget::editor_shortcut`을 부르지 않아서입니다. 이 묶음의 파일이 아니라 고치지 않았습니다. `route_editor`가 처리하지 않은 키를 `editor_shortcut`으로 해석해 `find.execute`를 부르면 됩니다. 제안 목록이 떠 있으면 미루는 조건은 `APP/domains/editor.rs` 7632행과 같게 둡니다.
- **AI 인라인 제안**: 자동 들여쓰기만 남은 줄을 떠나 다른 줄에서 제안이 떠 있을 때, 제안과 같은 글자를 치거나 단어·줄 단위로 받으면 제안이 사라질 수 있습니다. 위 줄을 비우는 변경이 같은 편집에 들어와 `APP/editor-ai-completion.rs` `Entry::reuse`(162행)가 변경 수가 커서 수와 다르다고 보고 버립니다. 글과 커서는 맞습니다. 이 묶음의 정리가 만든 차이이고 코드로만 확인했습니다(실행하지 않음). 변경 목록에서 `empties_blank_line`인 것을 빼고 그만큼 자리를 옮기면 됩니다. 이 묶음의 파일이 아니라 고치지 않았습니다.
- 점검에서 minor로 남긴 editorKeys-5~14(상자 선택, 단어 일부 이동 ⌃⌥←/→ 등)는 이 묶음의 대상이 아닙니다.

## 8. 원본과 다르게 둔 점

- 없습니다. 비교한 46가지에서 글과 커서가 모두 같습니다.
- 위 키는 macOS에서만 듣습니다. Windows·Linux의 Alt+PageUp/Down과 Ctrl+↑/↓ 스크롤은 넣지 않았습니다.

## 9. 실패에서 통과까지

- 고치기 전에 실행해 실패를 본 검사: 앱의 ⌥⌘F 초점, 앱의 자동 들여쓰기(25가지 중 16가지가 다름), UI의 ⌥⌘F 초점, UI의 컨트롤 커서 키(21가지 중 20가지가 다름. 나머지 하나는 원본에서도 무시되는 키), 감긴 줄의 ⌃A ⌃E, page 키 스크롤.
- 고치기 전에도 통과한 회귀 방지 검사: 본문의 찾기 키, `컨트롤_커서_키는_맥에서만_듣고_…`.
- **구현하면서 쓴 검사**: editor `tests/auto-whitespace.rs` 6개, 색 선택기, 사용자 지정 키와 제안 목록. 이 가운데 스니펫이 끝나지 않는 검사만 `change-journal.rs`를 고치기 전의 실패를 보았습니다. 나머지는 자리를 맞춘 뒤에 써서 실패 기록이 없습니다.
- 바꾼 기존 기대값은 없습니다.

## 10. 검증

target은 `TAIDE-lanes/targets/fix-desktop-37`, 모두 `--locked --offline`입니다. 앱 검사는 `--test-threads=2`에 휴지통 검사 3개를 `--skip`했습니다.

| 명령 | 결과 |
| --- | --- |
| editor `cargo test --no-fail-fast` | 509개 통과, 실패 0(원래 ignored 1) |
| UI `cargo test --no-fail-fast --features native-host,inspection`(필터 없음) | 1583개 통과, 실패 0 |
| 앱 lib `find keymap editor caret typing` | 591개 통과, 실패 0 |
| 앱 lib `completion snippet format save ai_edit emmet color diff peek typescript json css html undo string_audit` | 403개 통과, 1개 실패 → 단독 재실행 통과 |
| UI `cargo check --all-targets --features native-host,inspection` | 종료 0 |
| 앱 `cargo check --all-targets`, `--features inspection` | 종료 0 |
| editor·UI·앱 `cargo clippy --all-targets -- -D warnings` | 종료 0 |
| editor·UI·앱 `cargo fmt -- --check` | 종료 0 |

실패했던 1개는 `실제_markdown_토글은_편집기_식별자와_…`입니다. macOS의 `NSFont monospacedSystemFontOfSize`가 NULL을 돌려줘 앱을 띄우는 단계에서 멈췄고, 이번 변경을 지나기 전입니다.

실행하지 않은 것: 필터 없는 앱 전체 검사와 앱의 `tests/` 통합 검사(메인의 병합 게이트, 컴파일만 확인), 실제 창.

## 11. 드라이버 확인(배율 1)

| 시나리오 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| `keys-*-find` | 본문의 찾기 키가 모두 들음 | 같음 |
| `keys-*-scope` 두 줄 선택, ⌥⌘F, "foo" | 바꾸기 칸에 들어가고 No results | 찾기 칸에 들어가고 1 of 4 |
| `keys-*-typing` 저장한 `indent.txt` | `    abc\n    \n    \n    1` | `    abc\n\n\n    1` |
| 같은 시나리오의 `code.ts`, `java.java` | 빈 줄에 공백 2칸, 8칸 | 빈 줄이 빔. Java에서 ⌘Z 두 번에 들여쓴 빈 줄로 돌아옴 |
| `keys-*-cursor` 저장한 `keys.txt` | `secondAEBFNPOS`(커서가 움직이지 않음) | 키마다 자리가 바뀌고 ⌃O ⌃H ⌃D ⇧⌃E도 맞음 |
| 같은 시나리오의 `long.txt` | 첫 줄이 row 1 그대로 | ⌘PageDown row 36, ⌃PageDown row 37, 되돌리면 row 1. 커서는 1행 |

## 12. 사용자 실기

- [ ] 한글 입력기를 켠 채 ⌃A ⌃E ⌃B ⌃F ⌃N ⌃P ⌃D ⌃H ⌃O가 듣는지(드라이버는 입력기를 거치지 않음)
- [ ] 함수 안에서 Enter를 두 번 누르고 입력한 뒤 저장해 git diff에 공백 줄이 없는지
- [ ] 터미널에서 ⌃A ⌃E ⌃K가 앞과 같은지

## 13. 테스트 부채

- 커서가 수천 개일 때 Enter를 이어 누르는 시간은 재지 않았습니다. 줄마다 이분 탐색이라 커서 수에 비례하는 비용입니다. 느리다는 지적이 있으면 잽니다.
- 부드러운 스크롤을 켠 상태의 ⌘PageDown은 검사하지 않았습니다. 휠과 같은 경로를 씁니다.
- 비교(diff) 편집기에서 page 키의 양쪽 스크롤 맞춤은 확인하지 않았습니다.

## 14. 수정(리뷰 반영, 2026-12-24)

### 결함

찾기의 하나 바꾸기(`UI/editor-find.rs` `replace_one`)가 바꾼 글의 끝을 편집 전 자리로 계산했습니다. Enter가 남긴 공백 줄이 같은 편집으로 비워지면 그 바이트 수만큼 뒤를 가리켰습니다. 이 묶음이 넣은 정리 때문에 생긴 결함이고, 1절의 "fixed"와 4절의 "맞췄습니다"는 이때까지 과장이었습니다.

- 뒤가 영문이면 바로 다음 일치를 건너뛰고 그다음 일치를 골랐습니다.
- 뒤가 한글이면 자리가 글자 중간이라 선택이 거절됐습니다. 글은 바뀌었는데 다음 일치로 가지 못했습니다.

### 고친 것

편집 전에 `trim_auto_whitespace`로 옮긴 자리를 구해 다음 일치를 찾습니다. 원본은 자리를 줄과 열로 잡아(`MON/contrib/find/browser/findModel.js` 384-405) 위쪽 줄이 비워져도 바꾼 글의 바로 뒤에서 찾습니다.

| 검사 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| UI `하나_바꾸기는_다른_줄의_자동_들여쓰기를_비워도_바로_다음_일치를_고른다`(위쪽 줄, 한글, 아래쪽 줄) | 실패: 선택 17..20, 기대 13..16 | 통과 |
| 앱 `실제_app에서_enter_뒤의_하나_바꾸기는_자동_들여쓰기를_비워도_일치를_건너뛰지_않는다`(Enter, ⌥⌘F, 입력, Enter 두 번) | 실패: 같은 값 | 통과 |

두 검사 모두 첫 단언에서 멈췄으므로 한글 경우의 고치기 전 상태는 아래 드라이버로 확인했습니다.

| 시나리오 `replace-*` | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| `foo foo foo foo`에서 하나 바꾸기 두 번 | `x foo x foo`, 첫 번 뒤 "2 of 3" | `x x foo foo`, 첫 번 뒤 "1 of 3" |
| `foo한글 foo foo`에서 하나 바꾸기 두 번 | `x한글 foo foo`, 첫 번 뒤 "? of 2"로 선택 없음 | `x한글 x foo`, 첫 번 뒤 "1 of 2" |

### 같은 원인을 다시 찾은 결과

`EditorStore`로 편집을 적용하는 제품 코드의 호출부를 모두 다시 읽었습니다.

- 커서를 `selection_after`로 주거나 편집 뒤의 보기에서 읽는 곳은 저장소가 자리를 옮깁니다: 입력, 삭제, 붙여넣기, 끌어 놓기, 줄 명령, 들여쓰기 변환, 저장할 때의 정리, AI 편집.
- 문서 전체를 바꾸는 충돌 해결은 정리 대상이 아니고, 포맷·이름 바꾸기·코드 수정·IDE diff 되돌리기는 편집 뒤의 자리를 계산하지 않습니다.
- 자동 완성 목록은 변경 기록을 따라가므로 맞습니다. AI 인라인 제안만 다르고 7절에 적었습니다.

### 검증

| 명령 | 결과 |
| --- | --- |
| UI `cargo test --no-fail-fast --features native-host,inspection`(필터 없음) | 1591개 통과, 실패 0 |
| 앱 lib `editor_keys find`(`--test-threads=2`) | 19개 통과, 실패 0 |
| UI(`--features native-host,inspection`)·앱 `cargo clippy --all-targets -- -D warnings` | 종료 0 |
| editor·UI·앱 `cargo fmt -- --check` | 종료 0 |

editor crate는 이번에 바뀌지 않아 앞의 결과(widgets 문서 7절의 511개 통과)를 그대로 씁니다. 앱 lib의 다른 필터는 다시 돌리지 않았습니다.
