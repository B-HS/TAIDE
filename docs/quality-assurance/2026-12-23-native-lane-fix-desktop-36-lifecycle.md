# fix-desktop-36 lifecycle: 저장하지 않은 내용의 수명(종료, 이름 바꾸기, 탭 교체)

> 작성일: 2026-12-23 · lane `fix-desktop-36` 1/2 · 기준 커밋 `d3a3d6e0`
> 원본: `/Users/hyunseokbyun/development/TAIDE-lanes/old-taide`(v0.3.0). 약어 `APP` = `native/taide-native-app/src`, `ED` = `native/taide-native-editor/src`.
> 전문: `docs/utils/2026-12-13-native-fix-lanes/findings/fix-desktop-36-lifecycle.md`. 시나리오와 캡처: `TAIDE-lanes/parity/lanes/fix-desktop-36/{scenarios,shots}`(저장소 밖, `before-*`는 고치기 전, `after-*`는 고친 뒤).

## 1. id별 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| migration-1 | fixed(사용자 실기 남음) | `APP/application.rs` `request_exit`·`advance_exit`·`ExitRequest`, `APP/domains/editor.rs` `drafts`·`unsaved_outside_files`·`exit_dialog`, `APP/domains/{shell,commands,preview}.rs`(질문이 떠 있는지 묻는 조건) | 새 파일 `APP/application-document-lifecycle-tests.rs`의 `…직접_종료는…`, `…저장을_묻고_취소하면…`, `…저장을_고르면…`, `…저장이_실패하면…`, `…온_창_닫기를_버리지_않고…`, `…탭_닫기를_묻는_중에…`. 리뷰 반영 뒤 더한 검사는 10절 |
| language-4 | fixed | `APP/editor-rename-controller.rs`(`take_edited`), `APP/domains/editor.rs` `record_document_edit` | `…내장_이름_바꾸기는_미리보기_탭을…`, `…내장_이름_바꾸기는_입력과_같이_자동_저장을_예약한다`, `실제_app_ts_f2_rename은_열린_ts_문서를_함께_바꾸고_lib_이름은_거절한다`(두 탭의 저장 안 됨 단언 추가) |
| language-6 | fixed | `APP/domains/editor.rs` `release_tab`·`tick_editor_replaced_tabs`, `ED/store.rs` `ViewStore::iter`, `APP/editor-locations.rs` `owned_previews` | `…돌아온_파일을_닫을_때_오류_없이_문서를_놓는다`, `…버린_내용을_다시_열어도_보이지_않는다`, `실제_app은_다른_편집기의_peek가_보여_주는_파일의_탭도_오류_없이_닫고_문서를_놓는다` |
| seen-1 TypeScript 내장 빠른 수정이 저장 안 됨을 알리지 않음 | fixed | `APP/editor-code-actions-controller.rs` | `실제_app_ts_빠른수정은_…`(단언 추가) |
| seen-2 색 선택기로 바꾼 색이 저장 안 됨·초안에 반영되지 않음 | fixed | `APP/domains/editor.rs` `show_mounted_document` | `실제_app_css_색_앞에_견본을_그리고_…`(단언 추가) |
| seen-3 문서 포맷·언어 서버 편집이 예약된 자동 저장을 취소함 | fixed | `APP/domains/editor.rs` `record_document_edit` | `실제_app의_문서_포맷은_예약된_자동_저장을_취소하지_않는다` |
| seen-4 미리 본 파일이 256개가 되면 새 파일이 열리지 않음 | fixed | `APP/domains/editor.rs` `tick_editor_replaced_tabs`(`RETAINED_DOCUMENTS`) | `실제_app은_미리_본_파일이_문서_한도를_채워도_…` |
| seen-5 보조 창을 닫으면 프로젝트 밖 파일의 저장 안 됨 점이 사라짐 | fixed | `APP/domains/shell.rs` `close_auxiliary_window` | `실제_app_보조_창을_닫아도_프로젝트_밖_파일의_…` |
| seen-6 peek에서 친 마지막 입력이 종료 때 저장되지 않음 | fixed | `APP/peek-models.rs` `files`, `APP/domains/editor.rs` `unsaved_files` | `application-startup-tests.rs`의 peek 검사(단언 추가) |
| seen-7 종료 질문에서 "저장 안 함"을 골라도 예약된 자동 저장이 그 파일을 디스크에 씀 | fixed | `APP/domains/editor.rs` `flush_persistence` | `실제_app은_종료하며_버린_밖_파일을_예약된_자동_저장으로_쓰지_않는다` |
| seen-8 새 파일을 형식 맞춰 저장하다 실패하면 그 뒤로 저장이 말없이 되지 않음 | fixed | `APP/domains/editor.rs` `Reply::UntitledSaved` | `실제_app은_새_파일을_형식_맞춰_저장하다_실패해도_…` |

seen-1~seen-8이 고치기 전에 실패했다는 증거와 드라이버 확인은 id마다 다릅니다. 10.4절 표를 봅니다.

실제 앱 경로: `main.rs` → `NativeApplication` → `background_tick`(종료·탭 교체·이름 바꾸기 결과)과 `show_overlays`(`exit_dialog`).

## 2. 원본 동작과 정한 규칙

### 2.1 종료(migration-1)

- 원본은 프로젝트 밖 파일이면 초안(mirror)만 쓰지 않고(`use-editor-file-persistence.ts` 261), 종료 flush는 pane 하나의 실패를 삼키고 나머지를 저장합니다(`mirror-flush-registry.ts` 48-70). 응답이 없어도 제한 시간 뒤 끝납니다(`src-tauri/src/domain/window/commands.rs` `handle_close_requested`). 그래서 밖 파일의 편집은 원본에서 아무 말 없이 사라집니다.
- 메인 결정대로 초안을 둘 수 없는 파일이 있으면 끝내기 전에 묻습니다. 탭 닫기와 같은 대화상자(`tab.confirmCloseDirty*`)를 씁니다.

| 상황 | 동작 |
| --- | --- |
| 창 닫기 단추, ⌘Q(메뉴 `Quit`), 메인 창의 ⇧⌘W | 셋 다 메인 창의 `ViewportCommand::Close`라 `close_requested` 한 길로 들어옵니다. 밖 파일이 저장되지 않았으면 묻고, 없으면 바로 끝냅니다 |
| 저장 | 밖 파일을 디스크에 쓰고 끝냅니다. 하나라도 실패하면 오류 toast를 띄우고 다시 묻습니다 |
| 저장 안 함 | 그 파일만 버리고 다른 초안은 모두 저장합니다. 탭의 저장 안 됨 표시도 지워 다음 실행에 점이 남지 않습니다 |
| 취소·Escape | 창과 본문을 그대로 둡니다 |
| 저장(직접 저장, 자동 저장, 형식 맞추기)·탭 닫기·작업 공간 변경이 진행 중 | 앞에는 요청을 버렸습니다. 이제 `ExitRequest::Waiting`으로 두고 끝나는 대로 이어서 종료합니다. 디스크에 쓰는 중인 저장까지 기다리게 된 것은 리뷰 반영부터입니다(10.1절) |
| 질문이 떠 있는 동안 다른 길(IDE의 저장 요청)로 그 파일이 저장됨 | 물을 것이 없으므로 질문을 거두고 이어서 끝냅니다 |
| 종료 요청 뒤 | 예약된 자동 저장과 초안 쓰기를 새로 시작하지 않습니다. 초안은 종료 저장이 한 번에 씁니다. 취소하면 예약이 이어집니다 |
| 탭 닫기 질문이 떠 있음 | 그 질문을 거두고 종료합니다. 탭과 초안이 남습니다(원본도 대화상자와 함께 앱이 끝남) |
| 초안 쓰기 등 종료 저장이 실패 | 창을 유지하고 오류 toast를 띄웁니다(앞에는 기록만 남김) |
| 저장은 끝났는데 서비스 정리가 실패 | 끝냅니다. 앞에는 host가 끊긴 창이 남았습니다. 원본도 제한 시간 뒤 끝냅니다 |
| 묻지 못하는 직접 종료(Dock의 종료, 로그아웃 → `on_exit`) | 밖 파일은 건너뛰고 나머지 초안을 모두 저장합니다(원본과 같음) |
| 보조 창 닫기 | 탭이 메인 창으로 돌아가므로 묻지 않습니다. 저장 안 됨 점을 유지합니다(seen-5) |

- 창이 최소화돼 있으면 질문이 보이지 않으므로 질문을 띄울 때 그 창을 되살리고 앞으로 가져옵니다.

### 2.2 store를 직접 고치는 길(language-4)

원본은 모델이 바뀌면 어떤 편집이든 `onDidChangeModelContent` → `handleChange`(`use-editor-file-persistence.ts` 254-303)를 지나 저장 안 됨, 초안, 자동 저장이 함께 움직입니다. native는 고친 쪽이 알려야 하므로 길을 모두 찾았습니다. 언어 서버 전송(`reconcile_lsp`)과 문법·진단은 문서 revision을 매 프레임 비교하므로 알림과 무관하게 따라옵니다. Git 변경 막대는 원본처럼 저장된 파일 기준이고 편집 중 위치만 revision으로 옮깁니다.

| 길 | 고치기 전 | 지금 |
| --- | --- | --- |
| 글자 입력, 붙여넣기, 줄 명령, 완성·스니펫·Emmet 수락, AI 완성·인라인 편집 수락, 찾아 바꾸기, 값 바꾸기 | 편집기를 그리는 프레임이 알림 | 같음. 판정을 "그리기 앞뒤 revision이 다른가" 하나로 맞춤 |
| 색 선택기(`editor-colors.rs` `apply_color`) | **빠짐** — 판정 뒤에 고침 | 위 판정에 들어옴(seen-2) |
| 내장 이름 바꾸기 CSS·SCSS·HTML(`apply_builtin`) | **빠짐** | `record_document_edit` |
| 내장 이름 바꾸기 TypeScript·JavaScript, 열린 다른 문서 포함(`apply_documents`) | **빠짐** | `record_document_edit`(바뀐 문서마다) |
| 내장 빠른 수정(`editor-code-actions-controller.rs` `apply_builtin`) | **빠짐** | `record_document_edit`(seen-1) |
| 문서·선택·입력 중 포맷(`formatted_document`) | 저장 안 됨·초안은 알림, 자동 저장은 **취소** | `record_document_edit`(seen-3) |
| 언어 서버 `WorkspaceEdit`(이름 바꾸기, 코드 작업) | 위와 같음 | `record_document_edit` |
| 저장할 때 포맷·공백 정리 | 알림(자동 저장은 원본 `savingRef`처럼 예약하지 않음) | 같음 |
| 본문 메뉴의 잘라내기·붙여넣기, Git 충돌 해결 | `editor_menu_changes`로 다음 프레임에 알림 | 같음 |
| 디스크 변경 반영, 디스크·내 것 고르기, 초안 복원 | 응답 처리가 `SetDirty`를 보냄 | 같음 |
| Git diff·IDE diff의 가상 문서 | 저장할 파일이 없음 | 같음 |

`record_document_edit`는 문서의 모든 탭에 저장 안 됨을 표시하고 초안을 예약합니다. 자동 저장은 어느 pane에서든 보이는 문서만 예약합니다. 원본의 `handleChange`는 화면에 있는 편집기에서만 돌고, 뒤에 있는 탭의 편집은 저장 안 됨으로만 남기 때문입니다(`adoptUnobservedModelEdit`).

### 2.3 탭이 교체되거나 닫힐 때(language-6)

- 원본은 파일의 마지막 탭을 닫으면 모델을 버립니다(`tab-path-change.ts` `releaseClosedFileTabPath`). 미리보기 교체 때는 모델을 남겨 되돌아가면 스크롤이 유지됩니다.
- native도 마지막 탭을 닫으면 그 문서의 view를 모두 떼고 문서를 놓습니다. 교체된 탭의 view나 peek가 붙어 있어도 실패하지 않습니다.
- 미리보기 교체로 배치에서 사라진 탭의 view는 다음 프레임에 바로 뗍니다. 문서는 원본처럼 남깁니다.
- 닫기 요청이 진행 중인 탭은 닫기 처리가 끝날 때 뗍니다. 앞서 떼면 "닫혔다"고 보이는 시점과 실제로 끝나는 시점이 어긋납니다(`실제_markdown_두_뷰는_…` 검사가 잡음).
- 놓기에 실패하면 내부 오류 이름을 toast로 보이지 않고 기록에만 남깁니다. 탭은 이미 닫혔고 사용자가 할 일이 없습니다.

## 3. 검사가 놓쳤던 이유

- 종료 검사는 `shutdown()`에 초안 목록을 직접 넣어 `drafts()`가 전체를 거절하는 경우를 지나지 않았습니다. 프로젝트 밖 파일을 열고 끝내는 검사가 없었습니다.
- 이름 바꾸기·빠른 수정·색 선택기 검사는 본문 글자만 봤고 배치의 저장 안 됨, 다음 미리보기, 초안을 보지 않았습니다.
- 탭 닫기 검사는 미리보기 교체 없이 한 번 연 탭만 닫았습니다.
- 문서 한도는 단위 검사(`ED/tests/store.rs`)에만 있고 앱이 문서를 놓는지는 보지 않았습니다.

새 검사는 실제 App 하네스에서 여러 프레임을 돌리고, 입력은 키·글자 이벤트로 넣고, 결과는 배치·디스크·초안 파일로 봅니다.

## 4. 원본과 다르게 둔 점

| 다른 점 | 이유 |
| --- | --- |
| 프로젝트 밖 파일이 저장되지 않았으면 종료 전에 묻습니다 | 메인 결정. 원본은 말없이 버립니다 |
| 종료 저장이 실패하면 끝내지 않고 알립니다 | 기존 native 규칙(2026-12-22 lifecycle-parity)을 유지하고 알림만 더했습니다. 원본은 실패를 삼키고 끝나 초안을 잃습니다 |
| 탭이 없는 깨끗한 문서는 128개를 넘으면 오래된 것부터 놓습니다 | 원본은 한도 없이 쌓습니다. native store의 한도는 256개라 놓지 않으면 새 파일을 열 수 없습니다. 놓은 파일로 돌아가면 디스크에서 다시 읽고 스크롤은 처음부터입니다 |
| 보조 창을 닫아도 밖 파일의 저장 안 됨이 남습니다 | 원본은 창과 함께 편집이 사라져 점을 지웁니다. native는 편집이 살아 있습니다 |

## 5. 기대값을 고친 검사

| 검사 | 바뀐 것 | 근거 |
| --- | --- | --- |
| `application-failure-log-tests.rs` `실제_app_종료_주체가_결과없이_멈추면_…` | toast 0개 → 1개, 이름의 "toast없이" → "오류를_알린_뒤" | 2026-12-01 status-strings lane은 종료 실패를 기록만 하기로 했지만, 이번 메인 결정은 "닫기가 아무 말 없이 무시되면 안 된다"입니다. 기록 단언은 그대로입니다 |
| `application-exit-tests.rs` 종료 실패 경우 | 실패를 초안 목록의 `Err` 대신 보기 상태 캡처의 `Err`로 넣음 | `drafts()`가 더는 전체 실패를 돌려주지 않아 `shutdown`의 인자가 `Vec<Draft>`가 됐습니다. 확인하는 내용(실패해도 서비스가 정리됨)은 같습니다 |
| `application-lifecycle-parity-tests.rs` 창 닫기 | 오류 toast 단언 추가 | 위와 같은 결정 |

## 6. 검증

실패 → 통과:

- 고치기 전 코드에서 `document_lifecycle_tests`와 `lifecycle_parity_tests`를 돌려 17개 중 13개가 실패했습니다(새 검사 12개 전부, 창 닫기 toast 1개). 고친 뒤 모두 통과합니다.
- 이름 바꾸기 검사는 고치기 전에 "저장 안 됨" 단계를 지나 "초안" 단계에서 실패했습니다. 방금 만든 파일의 관찰 응답이 그때의 본문 상태로 `SetDirty`를 보낸 것으로 보입니다. 드라이버에서는 관찰이 없어 저장 안 됨도 생기지 않았습니다(7절).
- 그 가운데 대화상자 검사 3개는 처음에 제목 글자로 대화상자를 찾았고, 이 표시는 고친 뒤에도 찾지 못해 버튼 이름으로 바꿨습니다. 그래서 이 3개의 첫 실패는 결함의 증거가 되지 못합니다. 고치기 전 코드에는 종료를 묻는 길 자체가 없었습니다.
- 색 선택기(seen-2)는 단언을 먼저 넣고 실패(10초 대기 초과)를 본 뒤 고쳤습니다.
- TypeScript 이름 바꾸기·빠른 수정, 보조 창(seen-5), peek(seen-6, peek 탭 닫기)의 단언은 고친 뒤에 처음 돌렸습니다. 고치기 전 실패는 확인하지 못했습니다. TypeScript 이름 바꾸기는 점검의 `n3.json` 캡처가 고치기 전 모습입니다.

| 명령(공통 `--locked --offline --target-dir` 생략) | 결과 |
| --- | --- |
| 앱 `cargo test --lib -- --test-threads=2 draft close quit shutdown rename preview tab editor_store exit …`와 이웃 필터(view_state auxiliary startup peek locations colors markdown failure_log string_audit ide workspace css html json code_actions persistence 등), 휴지통 3개 제외 | 793 통과, 0 실패 |
| `taide-native-editor` 전체 검사 | 498 통과, 0 실패 |
| `taide-native-ui` 전체 검사(`--features native-host,inspection`, 필터 없음) | 1478 통과, 0 실패 |
| `cargo check --all-targets`: 편집기, UI(`native-host,inspection`), 앱(기본과 `inspection`) | 종료 코드 0 |
| `cargo clippy --all-targets -- -D warnings`: 편집기, 앱 | 종료 코드 0 |
| `cargo fmt -- --check`: 편집기, UI, 앱 | 종료 코드 0 |

## 7. 드라이버로 다시 눌러 본 결과

| 시나리오 | 고치기 전(`before-*`) | 고친 뒤(`after-*`) |
| --- | --- | --- |
| `ext-dirty` 밖 파일을 고치고 새 파일에 이어 쓴 직후 종료 | 기록에 `native direct exit failed: Forbidden`, 디스크 초안 "처음AAA" | 실패 기록 없음, 초안 "처음AAA끝ZZZ" |
| `css-rename` F2 뒤 app.ts 열기 | style.css 탭이 사라짐 | style.css가 점과 함께 남음. 같은 데이터로 다시 켜면 `.box`가 복원 안내와 함께 보임 |
| `html-rename` | 따로 보지 않음(점검의 h1과 같은 길) | page.html이 점과 함께 남음 |
| `ts-rename`(PATH를 줄여 언어 서버 없음) | 따로 보지 않음(점검의 n3) | user.ts가 점과 함께 남음 |
| `preview-close` A→B→A 뒤 ⌘W | `native editor: AttachedViews` | 알림 없음 |
| `preview-discard` 버린 뒤 다시 열기 | "// 버릴 내용"이 점 없이 보임 | 디스크 내용만 보임 |
| `json-panel` 파일 탭을 모두 닫음 | 문제 1개가 남음 | 0개, "발견된 문제가 없습니다" |

드라이버는 창 닫기 요청을 앱에 돌려주지 않아 종료 질문 대화상자는 찍지 못했습니다. 이 부분은 실제 App 검사로만 확인했습니다.

## 8. 사용자 실기

1. 터미널에서 프로젝트 밖 파일을 `taide <파일>`로 열고 고친 뒤 ⌘Q, 창의 빨간 단추, ⇧⌘W를 각각 눌러 "닫기 전에 저장할까요?"가 뜨는지, 취소·저장 안 함·저장이 맞게 되는지 봅니다.
2. 같은 상태에서 메인 창을 최소화하고 ⌘Q를 눌러 창이 되살아나며 질문이 보이는지 봅니다.
3. 보조 창에 초점을 두고 ⌘Q를 눌러 질문이 그 창에 뜨는지 봅니다.

## 9. 남은 위험과 테스트 부채

- 종료 저장이 실패했을 때의 알림 문구는 오류 내용을 그대로 보여 줍니다(예: 파일 시스템 오류 문장, 종료 작업이 멈춘 경우 영어 문장). 카탈로그에 종료 실패에 맞는 키가 없어 새로 만들지 않고 메인에 넘깁니다.
- 앱 설정 파일(settings.json 등을 편집기로 연 탭)은 원본처럼 초안이 없고 종료 때 묻지도 않습니다. 원본은 탭을 닫을 때도 묻지 않습니다. 이번 범위에서는 원본을 따랐습니다.
- 로그아웃·Dock 종료는 묻지 못하므로 프로젝트 밖 파일의 편집을 잃습니다(원본과 같음). winit 0.30.13에는 종료 확인(`applicationShouldTerminate`)을 받는 코드가 없습니다. 실제 OS 종료로 확인하지는 않았습니다.
- 최소화된 창을 되살리는 명령은 검사하지 않았습니다(창이 없는 하네스에서 확인할 수 없음). 실기 2번으로 봅니다. 창 표시 코드를 고칠 때 다시 확인합니다.
- 언어 서버 `WorkspaceEdit`의 자동 저장은 `record_document_edit`를 함께 쓰는 것까지만 확인했고 전용 검사는 없습니다. 문서 포맷 검사가 같은 함수를 지납니다.

## 10. 수정(2026-12-24, 리뷰 반영)

### 10.1 종료 질문 없이 앱이 잠기던 길(migration-1, 차단)

리뷰가 맞았습니다. `is_exit_blocked`는 `pending_format_saves`만 보고 디스크에 쓰는 중인 저장을 보지 않았습니다. 밖 파일을 저장하는 중에 끝내면 아직 dirty라 질문 상태(`Confirm`)가 되고, 이어 저장이 끝나면 물을 파일이 없어 대화상자가 그려지지 않는데 상태는 남았습니다. 편집기와 셸이 꺼진 채 닫기도 무시됐습니다.

- `Persistence::has_saving`을 더해 `is_exit_blocked`가 어떤 문서든 저장이 끝날 때까지 기다립니다. 형식 맞추기를 기다리는 저장도 같은 표시를 씁니다. 프로젝트 안 파일도 기다리므로, 저장 직후 끝내도 디스크와 같은 내용의 초안이 남지 않습니다.
- 질문이나 "저장하는 중" 상태에서 밖 파일이 하나도 남지 않으면 `advance_exit`가 `Waiting`으로 되돌립니다. 대화상자 없이 질문 상태가 남는 길이 없습니다.
- 저장이 끝나지 않으면 종료도 끝나지 않습니다. 전에도 `shutdown`이 host 작업을 끝까지 기다렸으므로 기다리는 시간은 늘지 않습니다.

### 10.2 "저장 안 함" 뒤의 자동 저장(seen-7, 비차단 지적)

리뷰는 종료가 막히는 순간에만 생기는 좁은 조건으로 봤지만, 더 쉽게 일어납니다. 질문이 떠 있는 동안 자동 저장 시각이 지나 있으면 "저장 안 함"을 누른 바로 그 프레임의 `flush_persistence`가 버린 파일을 디스크에 썼습니다. 종료 요청이 있으면 `flush_persistence`가 새 작업을 시작하지 않습니다.

### 10.3 새 파일 저장 실패 뒤의 저장 표시(seen-8)

`has_saving`을 쓰면서 저장 표시가 남는 길을 모두 확인했습니다. 형식을 맞춰 저장하는 새 파일의 쓰기가 실패하면 표시가 지워지지 않았습니다. 고치기 전에도 그 새 파일은 다시 저장되지 않았고(`begin_save`가 거절, 알림 없음), 그대로 두면 이번 변경으로 종료까지 막힐 자리였습니다. 실패 응답에서 표시를 지웁니다.

### 10.4 실패 → 통과와 seen 항목의 근거

| 검사(`application-document-lifecycle-tests.rs`) | 고치기 전 |
| --- | --- |
| `실제_app은_저장을_쓰는_중에_온_창_닫기를_…`(안·밖 파일) | 실패. 저장이 끝나기 전에 종료가 시작됨 |
| `실제_app은_밖_파일의_형식을_맞춰_저장하는_중에_…` | 실패. 저장 중인 파일을 물음 |
| `실제_app은_종료를_묻는_동안_다른_길로_저장이_끝나면_…` | 실패. 10초가 지나도 끝나지 않음(잠김) |
| `실제_app은_종료하며_버린_밖_파일을_예약된_자동_저장으로_…` | 실패. 버린 내용이 디스크에 있음 |
| `실제_app은_새_파일을_형식_맞춰_저장하다_실패해도_…` | 실패. 두 번째 저장이 일어나지 않음 |

앞의 두 검사는 앱의 변경 잠금(`begin_owned_mutation`)을 쥐어 쓰기를 멈춰 두고, 실제 ⌘S와 창 닫기 이벤트로 확인합니다. 기존 `…온_창_닫기를_버리지_않고…`는 `saving_untitled`를 직접 넣어 실제 저장을 지나지 않았고, 그래서 이 결함을 놓쳤습니다.

| id | 고치기 전 실패 | 드라이버(고친 뒤) |
| --- | --- | --- |
| seen-1 | 검사로는 확인하지 못함. 기준 커밋의 `apply_builtin`(`editor-code-actions-controller.rs` 535)에 알리는 코드가 없음 | `after-seen-quickfix`: ⌘. 뒤 Enter로 고치면 탭에 점이 생김 |
| seen-2 | 검사 실패를 확인함 | `after-seen-color`: 색을 바꾸면 탭에 점이 생김 |
| seen-3 | 이 검사만의 실패 기록은 남아 있지 않음. 기준 커밋의 `formatted_document`(`domains/editor.rs` 2463)가 자동 저장 시간을 0으로 넘겨 예약을 지움 | `after-seen-format`(자동 저장 1.5초): ⇧⌥F 직후 점이 있고, 뒤에 점이 사라지며 디스크가 포맷된 내용 |
| seen-4 | 검사 실패를 확인함 | `after-seen-many-preview`: 파일 262개의 검색 결과를 차례로 눌러 미리 봐도 마지막 파일이 열림. 실제로 열린 수는 세지 않음 |
| seen-5 | 검사로는 확인하지 못함. 기준 커밋의 `close_auxiliary_window`는 프로젝트가 없는 문서를 건너뜀 | 확인하지 못함. 드라이버가 보조 창을 다루지 않음 |
| seen-6 | 검사로는 확인하지 못함. 기준 커밋의 `drafts`(5717)는 `files`와 `untitled`만 돎 | `after-seen-peek`(실제 TypeScript 언어 서버): lib.ts를 열지 않고 peek에서 친 "// PK "가 종료 뒤 초안 파일에 있음 |
| seen-7, seen-8 | 검사 실패를 확인함 | 확인하지 못함. 드라이버는 창 닫기 요청과 저장할 곳 고르기를 다루지 않음 |

### 10.5 검증

공통 `--locked --offline --target-dir`는 생략합니다. 모두 마지막 코드에서 돌렸습니다.

| 명령 | 결과 |
| --- | --- |
| 앱 `cargo test --lib -- --test-threads=2 focus editor terminal breadcrumb draft close preview settings git save untitled mirror explorer workspace search exit quit shutdown`(휴지통 3개 제외) | 1092 통과, 0 실패 |
| 앱 `--lib` `startup auxiliary commands view_state shell ide markdown css html json typescript rename project application string_audit`에서 위와 겹치는 이름 제외 | 329 통과, 0 실패 |
| 앱 통합 검사 `persistence` `save` `untitled` `tabs` `host` `terminal-host` `disk` `missing_draft` | 86 통과, 0 실패 |
| 앱 `cargo clippy --all-targets -- -D warnings`, `cargo check --all-targets --features inspection` | 종료 코드 0 |
| `cargo fmt -- --check`: 앱, 편집기 | 종료 코드 0 |

편집기 crate는 이번에 비공개 함수의 doc 주석 하나만 지웠으므로 6절의 검사 결과를 그대로 씁니다. UI crate는 고치지 않았습니다.

### 10.6 그 밖의 리뷰 지적

- 비공개 함수의 `///` 4개(`abandon_tab_close`, `abandon_unsaved_close`, `keep_positions`, `follow_replacement`)를 지웠습니다.
- 종료 작업이 결과 없이 멈췄을 때의 영어 문장은 그대로입니다. 맞는 카탈로그 키가 없습니다(9절).
- 닫힌 탭의 문서를 놓지 못한 실패는 기록에만 남깁니다. 탭은 이미 닫혔고 사용자가 할 수 있는 일이 없습니다(2.3절).
- 형식 맞추기를 기다리는 동안(언어 서버가 답하지 않으면 최대 약 5초) 닫기를 누르면 이유가 보이지 않은 채 기다렸다가 끝납니다. 알릴 문구의 키가 없습니다.
- 탭 256개를 실제로 모두 열어 두면 새 파일 자리에 `native document admission: Capacity`가 나옵니다. 열린 탭의 문서는 놓을 수 없어 seen-4와 다른 문제이고 전부터 있던 한도입니다. 드라이버로 탐색기에서 262개를 열다가 봤습니다. 메인에 넘깁니다.
