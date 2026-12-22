# 2026-12-22 native lane fix-desktop-20 2/4: dialogs-previews

- 대상: d20-tag-snippet-dialogs, d20-plugin-manager, d20-status-error-banner, d20-preview-toolbars, d20-outline-rows, d20-sheet-truncation-line, d20-commit-textarea-line-height
- 약칭: UI = `native/taide-native-ui`, APP = `native/taide-native-app/src`
- GUI는 실행하지 않았습니다. 화면은 모두 headless egui 하네스와 실제 `NativeApplication` 프레임으로 쟀습니다.

## 1. 판정 표

| ID | 판정 | 고친 곳 | 검사 |
| --- | --- | --- | --- |
| d20-tag-snippet-dialogs | fixed. 제목·footer·닫기는 확인(결함 없음), 태그 입력 두 줄과 새 스니펫 파일의 언어 고르기 줄은 결함 | UI `ui-dialog.rs` `input`·`input_row`, `git-graph.rs` `tag_dialog`, `snippet-editor.rs` `show_new_file` | UI `태그_만들기_대화상자는_…`, `스니펫_새_파일_대화상자는_…` |
| d20-plugin-manager | fixed. 설정 Plugins section이 대응 화면의 전부. 이름이 긴 행과 빈 안내 상자는 결함 | UI `settings-sections-view.rs` `plugin_list`, `plugins` | UI `플러그인_목록_행은_…`, `플러그인이_없는_안내_상자는_…` |
| d20-status-error-banner | refuted. 대응 화면 `APP/status-error-banner.rs`가 있고 확인(결함 없음) | 검사만 추가 | APP `status_error_banner의_두_띠는_…` |
| d20-preview-toolbars | fixed. 슬라이드 목록·본문·시트 탭 줄은 확인(결함 없음), 발표 안내 띠와 시트 탭 모서리는 결함 | APP `preview_presentation_surface.rs` `disclaimer`, `preview_spreadsheet_surface.rs` | APP `실제_app_presentation_안내_띠와_…`, `실제_app_spreadsheet_시트_탭은_…` |
| d20-outline-rows | refuted. 확인(결함 없음) | 검사만 추가 | UI `outline_심볼_행은_…` |
| d20-sheet-truncation-line | fixed | APP `preview_spreadsheet_surface.rs` | APP `실제_app_spreadsheet_시트_탭은_…` |
| d20-commit-textarea-line-height | fixed. 벤더 코드는 고치지 않음 | UI `git-scm.rs` `commit_box` | UI `커밋_메시지_입력_줄은_…` |

태그 입력과 원인이 같은 경로로 열기·프로젝트 그룹·프로젝트 표시 편집 대화상자의 입력도 함께 고쳤습니다(10절).

## 2. 고치기 전후 통과 수

| 묶음 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| UI 새 검사 | 7개 중 1 통과, 6 실패 | 8개 모두 통과(1개는 고치면서 추가, 4.3절) |
| APP 새 검사 | 3개 중 1 통과, 2 실패 | 3개 모두 통과 |
| UI 전체(`--skip snippet_ --skip 설치된_monaco`) | 1210 통과, 0 실패 | 1218 통과, 0 실패 |
| UI `--test snippet-editor`(skip 없음) | 재지 않음 | 21 통과, 0 실패 |
| APP lib `preview settings git outline snippet` | 289 통과, 0 실패 | 291 통과, 0 실패(`status_error_banner` 1개를 더해 292로 실행) |

고치기 전 수는 앞 묶음(git-panels)의 변경이 들어 있는 작업 트리에서 쟀습니다.

## 3. 화면별 원본 규칙과 잰 대상

UI 검사와 상태 오류 띠 검사는 `pixels_per_point` 2.0에서, 실제 App 미리보기 검사는 1.0에서 허용 오차 0.3px로 쟀습니다. 입력 한 줄의 크기는 접근성 노드의 상자와 화면에 칠한 상자를 둘 다 보았습니다.

| 화면 | 원본 규칙(파일·줄) | 잰 대상 | 결과 |
| --- | --- | --- | --- |
| 태그 만들기 대화상자 틀·제목·대상 글·footer·닫기 | `create-tag-dialog.tsx` 44-75, `dialog.tsx` 74(`p-6 gap-4 sm:max-w-lg`), 82(`top-4 right-4`), 93(`gap-2 text-center sm:text-left`), 107(`flex-col-reverse gap-2 sm:flex-row sm:justify-end`) | 창 폭 800·500, 대상 12 | 확인(결함 없음). 전체 높이만 아래 입력 때문에 22px 작았음 |
| 태그 만들기 입력 두 줄 | `create-tag-dialog.tsx` 15 `rounded-sm border px-2 py-1 text-sm outline-none`, 51 `gap-2` | 창 폭 800·500, 입력 4와 글 4 | 결함: 높이 19 → 30, 글 왼쪽 4 → 9, 글 줄 15 → 20, 초점 테두리 색 |
| 새 스니펫 파일 대화상자 틀·제목·footer·닫기 | `new-snippet-file-dialog.tsx` 41-73 | 창 폭 1000·500, 언어·전역 두 상태, 대상 20 | 확인(결함 없음) |
| 새 스니펫 파일 언어 고르기 | `option-picker.tsx` 42-59 `flex items-center justify-between gap-3 text-xs`, 버튼 `w-32 shrink-0` | 같은 조건, 이름 4·버튼 4·고른 값 4 | 결함: 이름 없음, 버튼 폭 462(좁은 창 418) → 128 |
| 새 스니펫 파일 전역 이름 입력 | `new-snippet-file-dialog.tsx` 19, 53-62 | 입력 2와 글 2 | 확인(결함 없음). 전역을 고르면 버튼 8px 아래에 30px로 나옴 |
| 플러그인 행 | `plugin-list-body.tsx` 40-57: `gap-1.5`, 행 `rounded-md border px-3 py-2 gap-0.5 text-xs`, 줄 `items-center gap-2` | 행 4(짧은 이름 2, 긴 이름 2, 오류 1), 대상 22 | 결함: 긴 이름이 판 번호와 상태를 밀어냄. 짧은 이름 행과 오류 줄은 결함 없음 |
| 플러그인 빈 안내 상자 | `plugin-list-body.tsx` 33: `gap-1 rounded-md border border-dashed px-3 py-4` | 상자와 모서리 4, 글 2, 아래 버튼 | 결함: 높이 69 → 70, 왼쪽 0.5px, 각진 모서리 → 반지름 6 |
| 상태 오류 띠 두 개 | `status-error-banner.tsx` 9, 18-28: `fixed inset-x-0 items-center gap-2 px-3 py-1.5 text-xs`, 아이콘 14, 32px 쌓임 | 창 폭 1000·260(글이 접힘), 대상 12 | 확인(결함 없음) |
| 발표 미리보기 안내 띠 | `presentation-preview.tsx` 62-65: `items-center gap-2 px-3 py-1.5 text-xs`, 아이콘 14 | 한 줄 글과 접힌 글, 띠·글·아이콘 6 | 결함: 높이 30 → 28, 글이 접히면 아이콘이 가운데보다 23px 위 |
| 발표 미리보기 슬라이드 목록·본문 | 같은 파일 67-88: `w-48 border-r py-1`, 버튼 `px-3 py-1.5`, 본문 `px-4 py-3 gap-2 text-sm` | 슬라이드 6과 글 6, 세로 테두리 2, 문단 4 | 확인(결함 없음) |
| 시트 탭 줄 | `spreadsheet-preview.tsx` 53-72: `items-center gap-1 border-b px-2 py-1`, 탭 `rounded-sm px-2 py-1 text-xs` | 줄 1, 탭 3과 글 3 | 결함: 모서리 반지름 2 → 4. 크기·간격·글 가운데는 결함 없음 |
| 시트 잘림 안내 | 같은 파일 74-78: `border-b px-3 py-1 text-xs` | 줄·글·아래 테두리, 표의 첫 칸 | 결함: 높이 24 → 25 |
| outline 심볼 행 | `outline-symbol-row.tsx` 26-27, 63-82: `items-center gap-1.5 pr-2 text-xs`, 들여쓰기 8 + 깊이 x 16, 화살표 `size-3`, 아이콘 `size-3.5`, 이름·세부 글 `truncate` | 행 7(깊이 0~2, 자식 유무, 세부 글 유무, 긴 이름)과 접은 상태, 아이콘과 글 28 | 확인(결함 없음). 이름과 세부 글은 원본의 flex 줄임처럼 원래 폭에 비례해 줄어듦 |
| 커밋 메시지 입력 | `commit-box.tsx` 65: `py-1.5 pr-7 pl-2 text-xs` | 안내 글 1줄, 메시지 3줄, 막대 유무(3줄·4줄) | 결함: 줄 간격 14 → 16, 안쪽 높이 42 → 48, 넷째 줄의 막대 길이 52.9 → 47.4 |
| 경로로 열기·프로젝트 그룹·프로젝트 표시 편집 입력 | `open-project-by-path-dialog.tsx` 7, `project-group-dialog.tsx` 69-79, `project-display-dialog.tsx` 139-151 | 입력 3, 글 3, 옆 글 3 | 결함: 높이 19·18·18 → 30·26·26, 글 자리, 초점 테두리 색 |

### 3.1 플러그인 관리자 대조

원본의 `PluginManager`를 띄우는 곳은 `settings-plugins-section.tsx` 15-23 하나입니다. native에도 따로 띄우는 관리자 화면이 없으며, 설정 Plugins section(`plugins`, `plugin_list`)이 대응 화면의 전부입니다.

| 원본 | native | 결과 |
| --- | --- | --- |
| 조회 중 `settings.loading` 글(`plugin-list-body.tsx` 29) | `Status::Pending`의 같은 글(12/16, muted) | 같음 |
| 빈 목록과 조회 실패(`plugin-manager.tsx` 31의 기본값 `[]`, `plugin-list-body.tsx` 31-37) | `Status::Ready([])`·`Status::Failed`가 같은 안내 상자 | 상자 크기만 고침 |
| 이름·판 번호·상태(`plugin-list-body.tsx` 44-48) | 같은 순서와 색 | 긴 이름만 고침 |
| 켜기·끄기 버튼 없음(상태는 글로만 표시) | 버튼 없음 | 같음 |
| 제거 버튼(`plugin-list-body.tsx` 49-54, 14px, `ml-auto`) | `tooltip_icon_button` 14px, 행 오른쪽 끝 | 같음 |
| 오류 줄(`plugin-list-body.tsx` 56) | 2px 아래, 오류 색 | 같음 |
| 설치 버튼, 설치 중에는 비활성만(`plugin-install-button.tsx` 41-44). 회전 표시와 진행 글은 없음 | `enabled: !is_installing_plugin()` | 같음. 기존 검사 `plugins_버튼은_파일선택_새로고침_회전_폴더를_요청하고_진행중_비활성이다` |
| VSIX 가져오기·새로고침(진행 중 아이콘 회전)·폴더 열기(`plugin-manager.tsx` 56-67) | 같은 순서, 간격 8, 새로고침만 회전 | 같음 |

### 3.2 상태 오류 띠가 나오는 조건

원본은 로케일을 읽지 못했을 때 `locale-provider.tsx` 27-29가, 테마를 읽지 못했을 때 `theme-provider.tsx` 102-109가 띠를 그립니다. 둘 다 실패하면 테마 띠가 32px 아래에 놓입니다. native는 `APP/status-error-banner.rs` `show`가 같은 조건(`Failures { theme, locale }`)에서 모든 창의 위쪽에 그립니다. 조건과 재시도는 기존 실제 App 검사 `실제_app은_테마와_로케일_로드_실패를_상단_배너로_쌓고_재시도로_다시_불러온다`가 단언하고 있어, 이번에는 배치만 새로 쟀습니다.

## 4. 실패 → 통과 기록

### 4.1 UI 검사

| 검사 | 고치기 전 실패 |
| --- | --- |
| `태그_만들기_대화상자는_…` | 창 폭 800: 상자 215~425(원본 204~436), 입력 높이 19(30), 글 왼쪽 173(178), 글 줄 15(20), 테두리 상자 없음. 창 폭 500도 같은 차이 |
| `스니펫_새_파일_대화상자는_…` | `trigger width: 462 instead of 128`(창 폭 500은 418), `no label beside the trigger`. 언어·전역 두 상태 모두 |
| `플러그인_목록_행은_…` | 긴 이름의 사용 안 함 행에 판 번호가 그려지지 않아 `no "1.2.3"`으로 멈춤 |
| `플러그인이_없는_안내_상자는_…` | `box height: 69 instead of 70`, `box left: 260.5 instead of 261`. 모서리 단언을 더한 뒤 `rounded-md keeps the dashes 2.2781744 off the corner …: 0`이 네 모서리에서 |
| `대화상자_입력은_원본_px_2_py_1_rounded_sm처럼_…` | 높이 19·18·18(원본 30·26·26), 글 줄 15·14·14(20·16·16), 글 왼쪽 5px 차이, 초점 상태의 테두리 상자 없음 |
| `커밋_메시지_입력_줄은_…` | `row 1 top: 14 instead of 16`, `row 2 top: 28 instead of 32`, `field height: 42 instead of 48`, `4 lines thumb height: 52.941177 instead of 47.36842` |

### 4.2 실제 App 검사

| 검사 | 고치기 전 실패 |
| --- | --- |
| `실제_app_presentation_안내_띠와_…` | `band height: 30 instead of 28`, 접힌 글에서 `icon center y: 80.00073 instead of 103` |
| `실제_app_spreadsheet_시트_탭은_…` | `notice height: 24 instead of 25`, `first cell center: 134.5 instead of 135.5`, 아래 테두리 줄 없음, 탭 모서리 2(원본 4) |

### 4.3 검사를 쓰면서 바꾼 것

- `outline_심볼_행은_…`과 `status_error_banner의_두_띠는_…`은 처음 실행부터 통과했습니다. 고칠 결함이 없어 실패 기록도 없습니다.
- `대화상자_입력은_빈칸의_안내_글도_…`는 새 함수 `ui_dialog::input`의 안내 글 자리를 고정하는 검사라 함수와 함께 추가했습니다. 첫 실행은 빈 글까지 센 검사 쪽 잘못으로 실패해 빈 글을 빼도록 고쳤습니다.
- 플러그인 행의 첫 수정은 줄인 이름의 실제 글 폭만 차지해 상태가 제거 버튼보다 1~5px 앞에서 끝났습니다. 원본의 `truncate` 상자처럼 남은 폭 전체를 이름이 차지하도록 고쳤습니다.
- 미리보기 검사 두 개는 제품을 고치기 전에 검사 쪽을 먼저 바로잡았습니다. 표의 칸을 접근성 이름 대신 그려진 글로 찾게 했고, 스크롤 영역이 분할선의 소수 좌표를 정수 픽셀로 맞추는 것을 기대 위치에 반영했으며, 글이 접히는 경우를 더했습니다. 4.2절의 실패는 이렇게 바로잡은 검사로 얻은 기록입니다.
- 기존 검사의 기대값은 바꾸지 않았습니다.

## 5. 원본과 다르게 둔 점

- 원본의 고르기 줄과 입력 줄은 `<label>`이라 이름 글을 눌러도 버튼이나 입력이 반응합니다. native의 이름 글은 누름을 받지 않습니다. 설정 화면의 고르기 줄에도 있던 기존 차이이고 이번에는 배치만 맞췄습니다.
- 줄어든 플러그인 이름에 포인터를 올리면 전체 이름이 도움말로 나옵니다. 원본에는 없는 egui `Label`의 기본 동작이며, 고치기 전에도 그랬습니다.
- 플러그인 안내 상자의 점선 길이와 간격(3px)은 기존 값 그대로입니다. 브라우저가 정하는 점선 모양과는 다를 수 있습니다.

## 6. 이번에 고치지 않은 같은 종류의 화면

테마 편집기의 이름 입력(`theme-editor.tsx` 181, UI `theme-editor.rs` 311), 토큰 검색 입력(208, 400), 색 선택기의 hex 입력(`color-picker.tsx` 256, UI `theme-color-picker.rs` 405)도 egui 기본 틀을 씁니다. 코드로만 확인했고 크기는 재지 않았습니다. 앞의 두 입력은 원본에 `outline-none`이 없어 초점 표시 규칙이 대화상자 입력과 다르므로 `ui_dialog::input`을 그대로 쓸 수 없습니다. 이번 대상 화면이 아니라 후보로 남깁니다.

## 7. 사용자 실기 항목

| 조작 | 기대 결과 |
| --- | --- |
| Git 그래프에서 커밋을 우클릭해 태그 만들기를 엶 | 입력 두 줄의 높이가 버튼보다 조금 낮은 30px이고, 이름을 입력하는 동안에도 테두리 색이 그대로 |
| 설정 → 스니펫 관리 → 새 파일 | 왼쪽에 "언어 선택", 오른쪽에 짧은 고르기 버튼. "전역"을 고르면 아래에 이름 입력이 나타나고 바로 입력됨 |
| rail의 + → 경로로 열기, 프로젝트 우클릭 → 표시 편집, 그룹 만들기 | 입력의 높이와 안쪽 여백이 원본과 같고, 이름 글과 입력의 가운데가 같음 |
| 이름이 긴 플러그인을 설치하고 설정 → Plugins를 좁은 창에서 봄 | 이름만 줄고 판 번호와 "사용함"·"사용 안 함", 제거 버튼이 모두 보임 |
| pptx를 좁은 창에서 엶 | 경고 아이콘이 안내 글 묶음의 세로 가운데 |
| 500행이 넘는 xlsx를 엶 | 잘림 안내 아래의 가는 선이 글과 떨어져 있고, 시트 탭의 모서리가 조금 더 둥긂 |
| 커밋 메시지를 네 줄 이상 한글로 입력 | 줄 간격이 원본과 같고 조합 중인 글자의 밑줄이 줄에 맞음 |

## 8. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행 시점 |
| --- | --- | --- | --- | --- |
| 경로로 열기·프로젝트 그룹·표시 편집을 640px 미만 창에서 측정 | 창 폭 500 | 태그·스니펫 대화상자가 같은 `ui_dialog` 함수로 좁은 창을 잼 | 낮음 | 세 화면의 본문 배치를 바꿀 때 |
| 두 줄로 접힌 시트 잘림 안내 | 아주 좁은 편집기 영역 | 아래 테두리 여백은 글 줄 수와 관계없이 더해짐 | 낮음 | 시트 안내를 다시 고칠 때 |
| 한글 조합 중 커밋 입력의 밑줄 자리 | 실제 입력기 | headless로 입력기 그림을 비교할 수 없음. 스니펫 본문 입력이 같은 방식을 이미 씀 | 낮음 | 실기 7절 마지막 행 |
| 새 스니펫 파일 대화상자의 실제 App 검사 | 설정 탭에서 여는 전체 경로 | UI 검사가 설정 화면부터 실제 누름으로 대화상자를 엶 | 낮음 | 스니펫 편집기의 연결을 바꿀 때 |

## 9. 검증 명령과 결과

공통 인자는 `--manifest-path <crate>/Cargo.toml --locked --offline --target-dir …/targets/fix-desktop-20`입니다.

| 명령 | 종료 코드 | 결과 |
| --- | --- | --- |
| UI `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 0 | 1218 통과, 0 실패, 34 제외 |
| UI `cargo test --quiet --features native-host,inspection --test snippet-editor` | 0 | 21 통과, 0 실패 |
| APP `cargo test --quiet --lib -- preview settings git outline snippet status_error_banner --test-threads=2 --skip <휴지통 3개>` | 0 | 292 통과, 0 실패, 1214 제외 |
| APP 같은 명령에 `open_path project_rail shell_dialogs commands_tests explorer_views` 추가 | 0 | 311 통과, 0 실패, 1195 제외. 고친 대화상자를 쓰는 화면까지 포함 |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 0 | 통과 |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 0 | 통과. vendor crate 경고만 출력 |
| APP `cargo check --quiet --all-targets`(기본, `--features inspection` 각각) | 0 | 통과 |
| APP `cargo clippy --quiet --all-targets -- -D warnings`(기본, `--features inspection` 각각) | 0 | 통과. vendor crate 경고만 출력 |
| UI·APP `cargo fmt -- --check` | 0 | 차이 없음 |

292개를 실행한 뒤 바꾼 제품 코드는 플러그인 안내 상자의 모서리뿐이고, 311개 실행은 그 뒤에 했습니다. 새 문구를 추가하지 않아 string_audit는 실행하지 않았습니다. 앱 lib 전체 검사도 지시 범위 밖이라 실행하지 않았습니다.

## 10. 범위 밖 파일을 바꾼 사유

| 파일 | 변경 | 사유 |
| --- | --- | --- |
| UI `open-path-dialog.rs`, `project-group-dialog.rs`, `project-display-dialog.rs` | 입력을 `ui_dialog::input`으로 교체. 뒤의 둘은 줄을 `input_row`로 교체 | 태그 입력과 원본 클래스와 원인이 같은 결함. 먼저 실패 검사로 확인하고 고침 |
| UI `git-scm-sweep-tests.rs` | `git-tag-dialog-tests.rs` 선언 | 앞 묶음의 git 패널 하네스를 그대로 씀 |
| APP `domains/preview.rs`, `status-error-banner.rs` | 검사 모듈 선언 | 새 단언을 새 파일에 두기 위해 |

버그 문서는 `docs/bug/2026-12-22-native-sweep-dialog-inputs.md`, `-new-snippet-language-row.md`, `-plugin-list.md`, `-preview-bands.md`, `-commit-textarea-line-height.md` 다섯 개입니다. fix-desktop-11이 고친 검사 파일은 바꾸지 않았습니다.
