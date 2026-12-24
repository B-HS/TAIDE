# fix-desktop-42 final: 출시 직전 재확인에서 나온 결함

> 작성일: 2026-12-25 · lane `fix-desktop-42` 1/1 · 기준 커밋 `aa046e97`
> 대상과 메인 결정: `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-42-final.md`
> 원본: `old-taide`(v0.3.0), Monaco는 메인 저장소 `node_modules`. 경로 약어 `UI` = `native/taide-native-ui/src`, `APP` = `native/taide-native-app/src`.
> 시나리오와 캡처: `TAIDE-lanes/parity/lanes/fix-desktop-42/{scenarios,shots}`(저장소 밖).

## 1. id별 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| git-1 저장한 뒤의 blame | fixed | `APP/git-cache.rs` `follows_worktree`·`Invalidation::file`, `APP/domains/editor.rs` `Reply::Saved` | 앱 `실제_app에서_줄을_더해_저장하면_한_줄_표시와_전체_표시가_깜빡이지_않고_바로_새로_읽힌다`, `편집기_gutter와_blame은_그_경로_fs_변경을_따르고_…` |
| git-2 이름을 바꾼 파일의 diff 탭 | fixed | `crates/taide-git/src/service.rs` `diff_file` | crate `개명한_파일의_diff는_새_경로가_왼쪽에_생기면_원경로_대신_그것을_원본으로_쓴다`, 앱 `실제_app_개명_diff_탭은_연_채로_묶음을_하나씩_스테이지하고_커밋하거나_해제해도_남은_차이만_보인다` |
| explorer-6 JSON 아웃라인의 순서 | fixed | `UI/symbol-navigation.rs` `Tree::rows` | UI `outline은_공급자가_너비_우선으로_준_심볼도_…`, 앱 `실제_app의_json_아웃라인은_자식을_자기_부모_아래에_두고_접기와_화살표가_그_순서를_따른다` |
| explorer-7 닫은 찾기 창에서 다음·이전 일치 | fixed | `UI/editor-find.rs` `reveal` | UI `닫힌_찾기_창은_원본처럼_다음과_이전_일치로_가면_…`, 앱 `실제_app에서_닫은_찾기_창은_다음_이전_일치로_가면_일치_개수와_함께_다시_보이고_초점은_본문에_남는다` |
| preview-11 미리보기의 스크롤 자리 | fixed | `APP/editor-markdown.rs` 스크롤 저장 키 | 앱 `실제_markdown_미리보기는_처음_여는_문서를_맨_위에서_시작하고_본_문서는_보던_자리로_돌아간다` |
| preview-12 글이 없는 목록 항목 | fixed | `UI/editor-markup-preview.rs` `Block::List` | UI `미리보기_글이_없는_목록_항목도_번호와_점과_체크_상자마다_한_줄을_차지한다`, 앱 `실제_markdown_미리보기의_글이_없는_목록_항목은_…` |
| git-3 diff 안의 ⌘F | fixed | `UI/diff-find.rs`(새 파일), `UI/diff-view.rs`, `UI/editor-find-widget.rs`, `APP/domains/git.rs`, `APP/git-editor.rs`, `APP/terminal_surface.rs`, `APP/application.rs`, `APP/command-dispatch.rs`, `APP/shell_keymap.rs`, `UI/command-registry.rs` | 앱 `application-git-diff-find-tests.rs` 7개, UI `diff-view.rs` 3개, UI `editor-find.rs` `대화상자_뒤의_찾기_창은_…`, UI `diff_탭에서는_찾기_명령만_실행되고_…`. 표면마다 본 범위는 11절 |
| editorKeys-20 | fixed | git-3과 같음 | git-3과 같음 |
| seen-1 전체 blame 표시가 켤 때의 줄 수까지만 읽음 | fixed | `APP/git-blame.rs`, `APP/git-cache.rs` `Key::BlameOverlay`, `APP/domains/git.rs` | git-1의 앱 검사가 세 줄을 더해 저장한 뒤 마지막 줄 `a7`의 표시까지 단언 |
| seen-2 닫은 창을 ⌘F3으로 다시 열면 바꾸기 줄이 남아 있음 | fixed | `UI/editor-find.rs` `reveal` | 앱 `실제_app에서_바꾸기까지_열었다_닫은_찾기_창은_명령_f3으로_다시_열면_바꾸기_줄이_접혀_있다`(⌘F3, ⇧⌘F3), explorer-7의 UI 검사(`FindCommand::NextSelection` 경우). 고치기 전 실패는 보지 않음(6절) |

실제 앱 경로: `main.rs` → `NativeApplication` → `show_diff_tab`·`show_claude_diff_tab`·`show_git_file_history`·`show_conflict_compare` → `paint_surface` → `diff_view::show`·`show_bounded` → `diff_find::Finding`.

## 2. 검사가 놓쳤던 이유

- git-1: 캐시 단위 검사가 "blame은 파일 변경을 따르지 않는다"를 기대값으로 두고 있었습니다. blame이 HEAD 줄 번호로만 답하던 때에는 맞는 말이었고, `fix-desktop-35`가 저장된 파일 기준으로 바꾼 뒤에 틀린 기대값이 됐습니다. 저장을 거치는 App 검사는 없었습니다.
- git-2: 개명 diff 검사는 탭을 연 순간만 보았습니다. 탭을 연 채 색인이 바뀌는 경우가 없었습니다.
- explorer-6: `Tree` 검사의 표본이 언어 서버처럼 깊이 우선으로 늘어놓은 배열뿐이었습니다. JSON 심볼은 너비 우선입니다.
- explorer-7: 찾기 키 검사가 모두 창을 연 채로 시작했습니다.
- preview-11: 미리보기 스크롤 검사가 문서 하나만 썼습니다.
- preview-12: 목록 검사의 항목에 모두 글이 있었습니다.
- git-3·editorKeys-20: 단축키 점검(`application-shortcut-audit-tests.rs`)의 초점에 diff가 없습니다.

## 3. 원본 근거와 정한 규칙

### git-1

- 원본은 저장이 성공하면 그 프로젝트의 git 조회 전체를 무효화합니다(`file.query.ts` 131). 메인 결정에 따라 자기 경로만 다시 읽습니다. 저장한 때는 응답을 받은 프레임에 바로, 바깥에서 바뀐 때는 파일 변경 이벤트로 다시 읽습니다.
- 새 답이 올 때까지 캐시가 앞의 값을 돌려주므로 한 줄 표시와 전체 표시가 비지 않습니다. 앱 검사가 저장 뒤의 모든 프레임에서 두 표시를 단언합니다.
- seen-1: 원본은 전체 표시를 켤 때의 줄 수를 기억해 그 줄까지만 읽습니다(`use-editor-blame.ts` 34). 켠 채 두 줄 넘게 더하고 저장하면 파일 끝쪽 줄의 표시가 사라지므로, 파일 끝까지 읽습니다. `blame_range`는 파일 끝에서 멈춥니다.

### git-2

- 새 경로가 왼쪽(작업 트리 diff는 색인, 스테이지된 diff는 HEAD)에 있으면 그것을 쓰고, 없을 때만 옛 경로를 읽습니다(메인 결정).
- 오른쪽에 새 경로가 없으면 옛 경로도 읽지 않습니다. 스테이지를 모두 해제한 뒤의 스테이지된 쪽 탭이 "파일 전체 삭제"로 보이지 않고, 이름을 바꾸지 않은 새 파일을 해제했을 때처럼 차이가 없는 것으로 보입니다.

### explorer-7

- Monaco `matchFindAction`(`findController.js` 559-599)은 창이 닫혀 모델이 없으면 `controller.start`를 부르고, `_start`(236행 부근)가 `isRevealed`를 켜면서 닫혀 있던 창의 바꾸기 줄은 접습니다. `shouldFocus`는 `NoFocusChange`입니다. 일치가 없는 검색어여도 창은 열립니다.
- 앞 검색어는 그대로 두고, 비어 있을 때만 선택에서 가져옵니다.

### preview-11

- 스크롤 자리를 창, 칸, 문서로 나눠 기억합니다. 문서는 `DocumentId`입니다. 탐색기에서 연 미리보기 탭이 다른 파일로 바뀌었다 돌아와도 문서가 남아 있는 동안은 같은 자리로 돌아갑니다. 문서가 회수된 뒤 다시 열면 편집기처럼 맨 위에서 시작합니다.

### preview-12

- 내용이 없는 항목(블록이 없거나 빈 글뿐인 항목)은 `LINE_HEIGHT`(20px)를 차지합니다. 재현 확인자가 WKWebView에서 잰 값입니다. 빈 체크 상자도 같은 자리에 그립니다.

### git-3, editorKeys-20

- Monaco diff의 양쪽은 전체 contribution을 가진 코드 편집기라 찾기 창을 각자 갖습니다(`diffEditorEditors.js`, `standaloneCodeEditor.js` 279-281). native는 본문과 같은 `EditorFind`(보기마다 하나)와 `editor-find-widget.rs`를 양쪽에 붙입니다. 상자는 본문과 똑같이 `overlay_widgets`에 넣습니다.
- **첫 줄 위의 빈 띠**: Monaco는 찾기 창을 열면 첫 줄 위에 창 높이의 구역을 두고, diff는 한쪽의 구역만큼 다른 쪽에도 띠를 둬 줄을 맞춥니다. `make_shared_room`이 양쪽에 같은 띠를 두고 같은 만큼 스크롤합니다. 여는 순간에도 두 쪽의 줄이 어긋나지 않습니다(앱 검사가 프레임마다 단언).
- **키**: 초점이 있는 쪽의 본문이나 찾기 창에서 누른 키를 `route_diff_keymap`으로 보냅니다. 찾기 명령이면 그 쪽이 바로 실행하고, 앱 단축키는 본문처럼 창의 명령 목록으로 보냅니다. 다른 Monaco 명령은 지금처럼 diff에서 실행하지 않습니다.
- **초점이 없을 때**: ⌘F는 원본 `openFind`(`editor-area.tsx` 154-161)처럼 프로젝트 검색을 엽니다.
- **팔레트**: 활성 탭이 diff이면 찾기 명령만 켜집니다(`CommandContext::active_diff`). 마지막에 초점이 있던 쪽에서 실행하고, 처음에는 수정 쪽입니다.
- **읽기 전용**: 원본 쪽과 Git diff의 양쪽은 바꾸기 줄과 펼침 단추가 없고 ⌥⌘F는 아무 일도 하지 않습니다. Claude diff의 수정 쪽은 바꾸기까지 됩니다.
- **대화상자 안의 diff**: 파일 히스토리와 충돌 비교에서는 찾기 키만 그 diff가 받습니다. 나머지 키는 창이 지금까지 내리던 결정을 그대로 씁니다. 뒤에 있는 편집기의 명령으로 가지 않게 하기 위해서입니다. 파일 히스토리는 창의 키 처리보다 뒤에 그려지므로 `take_find_keys`가 찾기 키를 남겨 둡니다.
- **찾기 창 코드의 변경**: 대화상자 층 안에서는 새로 생긴 덮개 층이 첫 프레임에 초점을 받지 못해(egui `allows_interaction`), 받을 수 있는 프레임까지 초점 요청을 남겨 둡니다. 본문의 창은 지금처럼 같은 프레임에 초점을 받습니다. 대화상자 뒤에 있는 창은 기다리지 않습니다(11절).
- **스태시**: 원본과 native 모두 스태시에는 목록, 적용, 버리기만 있고 여는 diff가 없습니다(`old-taide/docs/features/git.md` 263-265). 확인할 표면이 없습니다.

## 4. 원본과 다르게 둔 점

| 항목 | 원본 | native | 이유 |
| --- | --- | --- | --- |
| 저장 뒤 다시 읽는 범위 | 프로젝트의 git 조회 전체 | 그 파일의 조회와 상태 | 메인 결정(자기 경로만) |
| 전체 blame 표시의 끝 | 켤 때의 줄 수 | 파일 끝 | 줄을 더해 저장하면 끝쪽 줄의 표시가 사라짐 |
| diff 탭의 팔레트 찾기 명령 | 활성 편집기가 없어 목록에 없음 | 찾기 명령만 켜짐 | 메인 결정 |
| 앞서 본 문서의 미리보기 | 상자를 다시 써 앞 문서의 자리가 남음 | 그 문서에서 보던 자리 | 메인 결정 |
| 파일 히스토리와 충돌 비교에서 찾기 창을 연 채 누른 Escape | Radix가 먼저 받아 대화상자가 닫힘(코드로 판단) | 찾기 창만 닫힘 | 메인 결정(Escape가 본문과 같게 들음) |
| 위에서 창을 닫은 뒤의 Escape | 해당 없음 | 일치가 선택돼 있으면 선택을 풀고, 한 번 더 눌러야 대화상자가 닫힘 | 이 lane 전부터 있던 편집기의 Escape 동작(`editor_surface.rs` `KeyAction::Escape`)이라 고치지 않음 |

## 5. 기대값을 바꾼 검사

| 검사 | 전 | 뒤 | 근거 |
| --- | --- | --- | --- |
| `git-cache-tests.rs` `편집기_gutter…` | `BlameLine`·`BlameOverlay`가 자기 경로의 변경을 따르지 않음 | 따름. 다른 경로는 따르지 않음 | git-1 메인 결정 |
| `git-blame-tests.rs` `overlay는_…` | 켤 때의 줄 수를 기억 | 누를 때마다 켜지고 꺼짐 | seen-1 |
| `git-gutter-tests.rs`, `application-commands-tests.rs` | `overlay()`의 줄 수 | `has_overlay()` | 위와 같은 상태의 이름. 단언의 뜻은 같음 |

`application-git-editor-tests.rs`의 충돌 blame 검사는 줄마다 표시를 모으는 부분을 함수(`overlay_on`)로 옮겼고 기대값은 그대로입니다. `application-settings-consumers-tests.rs`는 새 필드 `active_diff`만 채웠습니다.

## 6. 실패에서 통과로

고치기 전 코드에서 먼저 실행했습니다.

| 검사 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| crate 개명 diff | 왼쪽이 빈 글 | 통과 |
| UI 아웃라인 | `name, scripts, files, build, test, 0, nested` 순서 | 통과 |
| UI 닫힌 찾기 창 | 창이 보이지 않음 | 통과 |
| UI 빈 목록 항목 | 두 항목 사이 20px(기대 40px) | 통과 |
| 앱 blame 저장 | `phase=blame after save` 시간 초과 | 통과 |
| 앱 개명 diff | `phase=ROW 03` 시간 초과 | 통과 |
| 앱 JSON 아웃라인 | `name, scripts, dependencies, build, …` 순서 | 통과 |
| 앱 닫힌 찾기 창 | 닫기 단추가 그려지지 않음 | 통과 |
| 앱 미리보기 스크롤 | 처음 여는 문서가 359.99에서 시작 | 통과 |
| 앱 빈 목록 항목 | 20px(기대 40px) | 통과 |
| 앱 diff 찾기 4개(처음 쓴 것) | 모두 실패(찾기 창이 열리지 않음) | 통과 |
| UI `찾기_창을_연_채_좁혔다가_넓혀도_…`(리뷰 반영) | 넓힌 뒤 같은 줄이 13px 아래에 그려짐(좁은 폭에서 60이던 스크롤이 40이 아니라 27로 돌아옴) | 통과 |
| UI `대화상자_뒤의_찾기_창은_…`(리뷰 반영) | 창을 연 뒤 40프레임 모두 `repaint_delay` 0 | 통과 |

UI `diff-view.rs`의 두 검사(`찾기_창은_양쪽에_같은_빈_띠를_두어_…`, `읽기_전용_쪽의_찾기_창은_…`)와 `diff_탭에서는_찾기_명령만_…`는 새 필드가 있어야 컴파일되므로 구현한 뒤에 썼습니다. 고치기 전 실패는 앱 검사 4개로 확인했습니다. seen-1과 seen-2도 따로 실패를 보지 않았습니다. seen-2가 고치기 전에 틀렸다는 근거는 기준 커밋의 코드뿐입니다(`NextSelection`·`PreviousSelection` 분기가 `visible`만 켜고 `replace_visible`은 건드리지 않음). 리뷰 반영에서 더한 앱 검사(⌘F3, 단추, 먼 일치, 파일 이력 뒤의 편집기)는 이미 고친 코드에 쓴 것이라 고치기 전 실패가 없습니다.

## 7. 드라이버로 다시 누른 결과

고친 뒤에만 이 lane의 표본에서 돌렸습니다. 고치기 전의 재현은 재확인 점검(`verify-*`)의 캡처와 6절의 실패로 갈음했습니다.

| 시나리오 | 결과 |
| --- | --- |
| `a1-blame`, `a2-overlay` | 줄을 더해 저장하고 1.2초 뒤 한 줄 표시와 전체 표시가 "You, now - Uncommitted changes"(`a1-saved`, `a2-saved`) |
| `b1-rename`, `b2-rename-stage` | `data/config.json` → `data/settings.json`. 첫 묶음을 스테이지하면 둘째만 남고, 둘째까지 스테이지하면 차이가 없음(`b2-first`, `b2-second`) |
| `c1-json`, `c2-json` | `package.json`의 자식이 자기 부모 아래에 있고 접기와 화살표가 그 순서를 따름(`c1-open`, `c2-arrows`) |
| `d1-find` | Escape 뒤 ⌘G로 "1 of 3"과 창이 다시 보임(`d1-next`) |
| `e1-md` | 처음 여는 문서는 맨 위, 돌아온 두 문서는 같은 글이 같은 높이(920과 920, 770과 770) |
| `e2-empty` | 번호, 점, 체크 상자의 빈 항목이 한 줄씩 차지함 |
| `f1-diff-find` | 오른쪽과 왼쪽에서 찾기 창이 열리고 "4 of 10", 줄이 제자리이며 위로 스크롤하면 두 쪽이 함께 33px 내려옴(`f1-open`, `f1-typed`, `f1-left-top`) |
| `f2-commit-find` | 커밋의 파일 diff에서도 열림(`f2-find`) |
| `f3-history` | 파일 히스토리의 diff에서 찾고 ⌘G로 이동하고 Escape로 창만 닫힘(`f3-next`, `f3-escape`) |
| `h1-diff-options`(리뷰 반영) | diff 오른쪽에서 단추를 눌러 대소문자 구분은 "3 of 9", 끄고 온전한 낱말은 "1 of 2", 끄고 이전 일치는 "8 of 10", 닫기는 창만 닫음(`h1-case`, `h1-word`, `h1-previous`, `h1-closed`) |
| `h2-selection-next`(리뷰 반영) | ⌥⌘F로 바꾸기까지 열고 Escape, 낱말을 골라 ⌘F3을 누르면 "4 of 7"과 함께 바꾸기 줄이 접힌 창이 보임(`h2-replace`, `h2-reopened`) |
| `h3-history-escape`(리뷰 반영) | 파일 히스토리에서 Escape 첫 번째는 창, 두 번째는 일치의 선택, 세 번째는 패널(`h3-escape`, `h3-escape2`, `h3-escape3`) |
| `f4-find-buttons` | 다음 단추는 듣지만(4 → 5), 단추를 누른 뒤의 ⌘G는 듣지 않음. 본문과 같은 결함이며 `fix-desktop-40`이 고치는 항목이라 여기서는 고치지 않음 |

팔레트로 명령을 실행하면 초점이 본문으로 돌아오지 않아 그 뒤에 친 글자가 들어가지 않습니다(`a1-blame`의 끝, `g1-palette-focus`). 팔레트를 Escape로 닫으면 들어갑니다. 이미 알려진 search-2와 같은 증상이고 `fix-desktop-41`의 findings가 다루므로 고치지 않았습니다. diff 탭에서도 팔레트의 Find Next는 다음 일치로 가며 창을 다시 보이지만(4 → 5, `f5-diff-palette`), 바로 이어 누른 ⌘G는 같은 이유로 듣지 않습니다.

충돌 비교와 Claude diff는 드라이버로 누르지 않았습니다. 충돌이 난 저장소와 Claude의 요청을 이 lane의 표본에서 만들 수 없었습니다. 근거는 실제 App 검사뿐이고, 본 범위는 11절의 표와 같습니다.

## 8. 검증

| 명령(공통 인자 생략) | 결과 |
| --- | --- |
| `cargo test` `crates/taide-git`(휴지통 검사 이름 4개 제외) | 136 통과, 0 실패 |
| `cargo clippy --all-targets -- -D warnings` `crates/taide-git`, UI(`--features native-host,inspection`), 앱 | 종료 코드 0 |
| `cargo check --all-targets --features native-host,inspection` UI | 종료 코드 0 |
| `cargo test --features native-host,inspection` UI 전체(필터 없음) | 1621 통과, 0 실패 |
| `cargo check --all-targets` 앱, 기본과 `--features inspection` | 종료 코드 0 |
| 앱 lib, findings 파일의 필터 11개 | 114 통과, 0 실패 |
| 앱 lib, `domains::git::`·`git_cache`·`git_blame`·`git_gutter` | 107 통과, 0 실패 |
| 앱 lib, `string_audit`·`shortcut_audit`·`commands_tests`·`command_dispatch`·`keymap`·`terminal_surface`·`settings_consumers`·`boundary`·`view_state`·`document_lifecycle`·`peek`·`locations` | 323 통과, 0 실패 |
| `cargo fmt -- --check` 세 crate | 종료 코드 0 |

findings 파일의 필터 이름 가운데 `git_diff`·`git_changes`·`git_editor`·`git_commit`·`git_context_menu`는 모듈 경로(`git::diff_tests` 등)와 글자가 달라 그 모듈 전체를 고르지 않습니다. 그래서 `domains::git::`을 따로 돌렸습니다. 앱 전체 검사는 병합 게이트에 남깁니다.

## 9. 사용자 실기 항목

- 저장소의 파일에 줄을 더해 저장한 뒤 편집기 아래 blame이 바로 바뀌는지
- Git diff의 양쪽에서 ⌘F, ⌘G, ⇧⌘G, F3, Escape
- Claude diff의 수정 쪽에서 바꾸기

## 10. 테스트 부채

| 재현 조건 | 생략 이유 | 남은 위험 | 실행이 필요한 때 |
| --- | --- | --- | --- |
| diff 양쪽의 찾기 창을 함께 연 채, 나중에 연 쪽의 선택이 창 뒤에 있음 | 드문 조합 | 그 줄이 창 아래로 내려오지 않음. 위로 스크롤하면 보임 | 이 조합의 제보가 있을 때 |
| `fix-desktop-40` 병합 뒤 diff 찾기 창의 단추 누름과 초점 | 그 lane의 변경이 이 worktree에 없음 | 상자를 `overlay_widgets`에 넣었지만 합친 상태는 보지 않음 | 두 lane을 병합한 뒤 `f4-find-buttons` |
| 이전의 미변경 영역 숨김을 켠 diff에서 숨은 줄의 일치로 이동 | 커서가 옮겨지면 펼치는 기존 경로를 그대로 씀 | 첫 이동에서 스크롤 자리가 어긋날 수 있음 | 숨김 관련 코드를 고칠 때 |
| 충돌 비교와 Claude diff에서 찾기 창의 옵션·다음·이전 단추 누름 | 같은 `diff_find::Finding`을 쓰고, 단추는 Git diff의 양쪽에서 확인함 | 대화상자 층에서 단추 누름이 다르게 들을 수 있음(충돌 비교의 닫기 단추만 확인) | `fix-desktop-40` 병합 뒤 단추와 초점을 다시 볼 때 |

## 11. 리뷰 반영(2026-12-25)

차단 항목은 없었습니다. 과대 판정 세 건은 검사를 더해 근거를 채웠고, 채우지 못한 범위는 아래 표에 그대로 적었습니다.

### 표면마다 확인한 것

"앱"은 실제 App 검사, "드라이버"는 창 없는 실행입니다. 빈 칸은 확인하지 않은 것입니다.

| 표면 | 본 쪽 | ⌘F와 입력 | ⌘G·⇧⌘G | F3·Enter·옵션 단축키 | Escape | 옵션·다음·이전 단추 | 닫기 단추 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| Git diff | 양쪽 | 앱, 드라이버 | 앱, 드라이버(⌘G) | 앱 | 앱, 드라이버 | 앱(양쪽), 드라이버(오른쪽) | 앱(양쪽), 드라이버(오른쪽) |
| 커밋의 파일 diff | 양쪽 | 앱, 드라이버 | 앱 | 앱 | 앱 | | |
| Claude diff | 양쪽 | 앱 | 앱 | | 앱 | | |
| 파일 히스토리 | 수정 쪽(inline) | 앱, 드라이버 | 앱, 드라이버(⌘G) | | 앱, 드라이버 | | |
| 충돌 비교 | 수정 쪽 | 앱 | 앱 | | 앱 | | 앱 |

파일 히스토리와 충돌 비교에서는 Escape가 찾기 창만 닫고 대화상자는 남는 것, 그 뒤의 Escape로 대화상자가 닫히는 것까지 단언합니다. 닫기 단추는 충돌 비교에서만 눌렀습니다.

### 비차단 항목

| 항목 | 처리 |
| --- | --- |
| diff의 폭을 좁혔다 넓히면 스크롤이 33px 튐 | 실제 결함입니다. 수정 쪽 창을 연 채 inline으로 좁히고 닫은 뒤 넓히는 검사로 재현했습니다. 그리지 않는 쪽의 구역 기억(`EditorFind.zone`)을 비우고(`UI/diff-find.rs` `Finding::begin`), inline에서 나올 때는 수정 쪽의 스크롤을 따릅니다(`UI/diff-view.rs`). |
| 대화상자 뒤의 찾기 창이 매 프레임 다시 그리기를 부름 | 실제 결함입니다. 창이 놓인 층은 입력을 받을 수 있는데 새로 생긴 덮개 층만 아직 못 받는 때에만 초점을 기다립니다(`UI/editor-find-widget.rs` `paint`). 대화상자 뒤의 창은 이 lane 전과 같이 기다리지 않습니다. 앱 검사 `실제_app_파일_이력_뒤의_편집기에서_연_찾기_창은_…`이 팔레트의 찾기를 파일 히스토리 뒤에서 실행해 멈춰 있는지와, 닫은 뒤 친 글자가 찾기 칸으로 가지 않는지를 봅니다. |
| 비공개 항목과 검사 도우미의 `///` | 이 lane이 더한 것 가운데 비공개와 `pub(super)` 항목, 검사 도우미의 주석을 지웠습니다. |
| diff에서 먼 일치로 갈 때 양쪽이 함께 스크롤하는지 | 앱 검사 `실제_app_diff에서_먼_일치로_가면_양쪽이_함께_스크롤해_그_줄을_같은_높이에_보인다`를 더했습니다. 200줄 파일의 151번째 줄로 가며 양쪽에서 봅니다. |
| `fix-desktop-40` 병합 뒤 다시 돌릴 것 | `f4-find-buttons`, `h1-diff-options`, `application-git-diff-find-tests.rs` 7개, UI `editor-find.rs`의 `대화상자_뒤의_찾기_창은_…`. `editor-find-widget.rs`의 `paint`(초점)와 `make_room`이 그 lane의 변경과 겹칩니다. |

이번에 다시 돌린 것은 UI의 clippy와 전체 검사, 앱의 clippy, `--features inspection` check, lib 필터 세 묶음, `cargo fmt`이고 8절의 수는 이번 결과입니다. 드라이버는 `f1-diff-find`, `h1`, `h2`, `h3`만 다시 돌렸습니다. `crates/taide-git`은 이번에 바뀌지 않아 앞의 결과(136 통과)를 그대로 씁니다.
