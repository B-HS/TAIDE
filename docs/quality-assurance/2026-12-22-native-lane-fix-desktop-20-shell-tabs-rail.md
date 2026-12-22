# 2026-12-22 native lane fix-desktop-20 3/4: shell-tabs-rail

- 대상: s20-editor-tab-bar, s20-rail-group-header-add-menu
- 약칭: UI = `native/taide-native-ui`, APP = `native/taide-native-app/src`
- GUI는 실행하지 않았습니다. 화면은 headless egui 하네스와 실제 `NativeApplication` 프레임으로 쟀습니다.

## 1. 판정 표

| ID | 판정 | 고친 곳 | 검사 |
| --- | --- | --- | --- |
| s20-editor-tab-bar | fixed. 탭 안의 배치는 확인(결함 없음). 제목 글자 크기와 더하기 버튼은 결함 | UI `shell.rs` `tab_face`, `tab_drag_feedback`, `pane_tree`, `lucide-icons.rs` | UI `탭은_상태마다_…`, `끄는_탭의_미리보기도_…`, `탭바_더하기_버튼은_원본_px_1_items_center처럼_…`, APP `실제_app_탭과_rail은_…` |
| s20-rail-group-header-add-menu | fixed. 그룹 머리 안의 배치와 추가 메뉴는 확인(결함 없음). rail의 간격, 가로 가운데, 구분선, 더하기 그림은 결함 | UI `shell.rs` `project_rail`, `group_header`, `add_project_menu` | UI `rail은_원본_w_14_border_r_items_center_gap_1_py_2처럼_…`, `rail_추가메뉴는_원본_side_right_align_start_p_1처럼_…`, APP `실제_app_탭과_rail은_…` |

## 2. 고치기 전후 통과 수

| 묶음 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| UI 새 검사(`tests/workbench/shell-tabs-rail.rs`) | 4개 중 1 통과, 3 실패 | 5개 모두 통과(1개는 고친 뒤에 추가, 4.2절) |
| UI 전체(`--skip snippet_ --skip 설치된_monaco`) | 1218 통과, 0 실패 | 1223 통과, 0 실패 |
| APP lib `tab rail shell_layout` | 91 통과, 0 실패 | 92 통과, 0 실패 |

고치기 전 수는 앞 두 묶음(git-panels, dialogs-previews)의 변경이 들어 있는 작업 트리에서 쟀습니다.

## 3. 화면별 원본 규칙과 잰 대상

새 검사는 모두 `pixels_per_point` 2.0에서 허용 오차 0.3px로 쟀습니다. `button_audit`의 허용 오차 0.5px은 테두리 1px 때문에 생기는 0.5px 어긋남을 잡지 못하기 때문입니다. 표의 탭 줄 좌표는 줄의 위끝, rail 좌표는 rail의 왼쪽 위가 기준입니다.

### 3.1 탭 줄

잰 대상은 UI에서 탭 9개(고정, 고정하고 변경, 활성, 최소 폭, 보통, 미리보기, 변경, 에이전트 터미널, 최대 폭)와 hover한 탭 3개, 끌기 미리보기 탭 1개, 더하기 버튼 3경우(탭 하나, 넘침, 좁은 창)이고, 실제 App에서 파일 탭 3개와 더하기 버튼 1개입니다.

| 화면 | 원본 규칙(파일·줄) | 결과 |
| --- | --- | --- |
| 탭 상자 | `tab-item.tsx` 51: `h-9 max-w-52 min-w-24 items-center gap-1.5 border-r px-3 text-xs` | 확인(결함 없음): 높이 36, 왼쪽 12, 오른쪽 12 + 테두리 1, 폭 = 제목 + 67을 96과 208 사이로 제한, 옆 탭과 간격 0 |
| 탭 아이콘 칸 | 같은 파일 41: `size-3.5 items-center justify-center` | 확인(결함 없음): 14px, 세로 가운데 18, 제목까지 6 |
| 탭 제목 | 같은 파일 51 `text-xs`, 66 `truncate`, 미리보기 `italic` | 결함: 글자 13px → 12px. 세로 가운데 18은 결함 없음 |
| 닫기, 고정 해제 버튼 | 같은 파일 67-86: `size-4`, 그림 `size-3` | 확인(결함 없음): 16px, 세로 가운데 18, 그림은 버튼 가운데 |
| 변경 점과 닫기 그림의 바뀜 | 같은 파일 71-75: 점 `size-2 group-hover:hidden`, 그림 `hidden group-hover:block` | 확인(결함 없음): 평소에는 점만, 탭 hover에는 그림만 그리고 둘의 중심이 같음. hover해도 탭의 위치와 폭은 그대로 |
| 끌기 미리보기 탭 | `editor-area.tsx` 536-552(같은 `TabItem`) | 결함: 글자 13px → 12px. 아이콘과의 간격 6, 세로 가운데는 결함 없음 |
| 더하기 버튼 칸 | `pane-tab-bar.tsx` 281: `h-9 shrink-0 items-center border-b px-1` | 결함: 오른쪽 여백 8 → 4, 세로 가운데 18 → 17.5, 탭 목록의 오른쪽 끝 40 앞 → 32 앞 |
| 더하기 그림 | `tab-bar-add-menu.tsx` 9 `size-6 items-center justify-center`, 29 `Plus size-3.5` | 결함: 14px 폭의 1px 선 → 14px lucide `Plus` |

### 3.2 rail과 추가 메뉴

잰 대상은 UI에서 세 장면(그룹 2개와 미분류 2개, 그룹 1개만, 미분류 2개만)의 그룹 머리 3개, 프로젝트 6개, 더하기와 설정 버튼 6개, 추가 메뉴의 항목 5개이고, 실제 App에서 그룹 머리 1개, 프로젝트 3개, 더하기와 설정 버튼 2개입니다.

| 화면 | 원본 규칙(파일·줄) | 결과 |
| --- | --- | --- |
| rail 세로 줄 | `app-sidebar.tsx` 153: `w-14 flex-col items-center gap-1 border-r py-2` | 결함: 간격 3 → 4, 가로 가운데 28 → 27.5(테두리를 뺀 55px의 가운데). 위 여백 8은 결함 없음 |
| 그룹 묶음 | 같은 파일 156: `flex-col items-center gap-1` | 결함: 그룹 머리와 첫 프로젝트의 간격 6 → 4 |
| 그룹 머리 | `sortable-project-group-header.tsx` 101-105: `w-11 items-center gap-0.5 rounded-sm px-1 py-0.5`, 화살표 `size-3`, 이름 `truncate text-[9px]` | 확인(결함 없음): 44x17.5, 화살표 왼쪽 4, 이름은 왼쪽 18부터 오른쪽 여백 4 안, 둘 다 세로 가운데 |
| 미분류 위 구분선 | `app-sidebar.tsx` 172: `border-t pt-1` | 결함: 선의 위끝이 0.5px 위 → 테두리 자리와 같음. 선과 첫 프로젝트의 간격 4는 결함 없음 |
| 프로젝트 버튼 | `project-icon-button.tsx` 51-55: `size-10 items-center justify-center`, 활성 표시 `left-0 h-5 w-0.5 -translate-x-1.5` | 확인(결함 없음): 40px, 그림 가운데, 활성 표시 2x20이 버튼 왼쪽 6px 밖 세로 가운데 |
| 더하기 버튼 | `sidebar-add-project-menu.tsx` 17 `size-10`, 44 `Plus size-5` | 결함: 20px 폭의 1.5px 선 → 20px lucide `Plus`. 버튼 크기는 결함 없음 |
| 설정 버튼 | `app-sidebar.tsx` 201-208: `mt-auto size-10`, 그림 `size-5` | 확인(결함 없음): 아래 여백 8, 그림 가운데 |
| 추가 메뉴 상자 | `sidebar-add-project-menu.tsx` 49 `align='start' side='right'`, `dropdown-menu.tsx` 21, 28 `sideOffset = 4`, `border p-1` | 확인(결함 없음): 버튼 오른쪽 4px, 버튼과 같은 위끝, 마지막 항목 아래 5px |
| 추가 메뉴 항목 | `dropdown-menu.tsx` 56 `px-2 py-1.5 text-sm`, 118, 128, `sidebar-add-project-menu.tsx` 59 `text-xs`, 65 `flex-col items-start gap-0` | 확인(결함 없음): 2026-12-15 결정대로 아이콘이 없고 두 항목, 최근 항목 제목, 최근 프로젝트 두 줄의 글자가 모두 상자 왼쪽 13px에서 시작. 경로 없는 프로젝트는 경고 그림이 13px에서 시작하고 글은 4px 뒤 |

## 4. 실패 → 통과 기록

### 4.1 고치기 전 실패

| 검사 | 고치기 전 실패 |
| --- | --- |
| `탭은_상태마다_…` | 잰 탭 12개 모두 `text-xs: 13 instead of 12`. 다른 단언은 처음부터 통과 |
| `탭바_더하기_버튼은_원본_px_1_items_center처럼_…` | `px-1 right: 8 instead of 4`, `center y above border-b: 47 instead of 46.5`, `one size-3.5 lucide Plus, not []`, `tab list right edge: 1760 instead of 1768`. 세 경우 모두 |
| `rail은_원본_w_14_border_r_…` | `center x left of border-r: 28 instead of 27.5`(모든 항목), `project-0 top: 60.5 instead of 58.5`(그룹 머리 아래), `g top: 103.5 instead of 104.5`, `border-t top: 126.5 instead of 125`, `one size-5 lucide Plus: []` |
| `rail_추가메뉴는_…` | 처음부터 통과. 판정 근거로 남김 |

### 4.2 검사를 쓰면서 바꾼 것

- rail 검사의 첫 실행은 프로젝트가 하나도 없는 장면에서 멈췄습니다. 원본 `app-shell.tsx` 183-201도 프로젝트가 없으면 rail을 그리지 않으므로 검사 설계의 잘못이었고, 그 장면을 뺀 뒤 4.1절의 기록을 얻었습니다.
- `끄는_탭의_미리보기도_…`와 실제 App 검사는 고친 뒤에 추가했습니다. 두 검사가 고치기 전에 실패한 기록은 없습니다. 끌기 미리보기의 제목은 고치기 전 코드가 탭과 같은 `TextStyle::Button`(13px)을 쓰는 것을 코드로 확인했습니다.
- 기존 도우미 `assert_menu_items_without_icons`(`tests/workbench.rs`)를 좁혔습니다. 프로젝트 메뉴는 rail 위에 겹쳐 열리는데, 도우미가 메뉴 아래에 깔린 rail의 더하기 그림까지 메뉴 아이콘으로 셌습니다. 전에는 그림이 선이라 걸리지 않았습니다. 이제 메뉴 상자보다 나중에 칠한 그림만 봅니다. 메뉴 안에 아이콘이 있으면 실패하는 단언은 그대로입니다.
- 기존 검사의 기대값은 바꾸지 않았습니다. rail 가운데를 56px의 가운데로 단언하는 `프로젝트_그룹_헤더는_…`는 배율 1에서 그리며, 스크롤 영역이 위치를 정수 픽셀로 맞추어 28에 놓이므로 그대로 통과합니다.

## 5. 원본과 다르게 둔 점

- 최소 폭 탭의 닫기 버튼은 오른쪽 끝에 있습니다(2026-12-03 shell-74 결정). 원본은 `ml-auto`를 `IconButton`의 `className`에 주는데, 이 값은 바깥 `span`이 아니라 안쪽 버튼에 붙어(`icon-button.tsx` 33-40) 효과가 없습니다. 그래서 원본의 닫기 버튼은 짧은 제목 바로 뒤에 놓입니다. `ml-auto`를 쓴 의도와 다른 원본 결함이라 재현하지 않습니다.
- 경로 없는 최근 프로젝트의 안내 글과 경로 사이는 원본이 `gap-1`(4px)이고 native는 공백 한 칸입니다. 두 글을 한 줄로 그리는 기존 구조이고 Welcome 화면과 함께 쓰는 함수라 바꾸지 않았습니다.
- rail은 항목이 많으면 스크롤됩니다. 원본에는 스크롤이 없습니다. 기존 차이입니다.

## 6. 이번에 고치지 않은 후보

이 묶음의 제품 변경은 정렬에 필요한 줄로 한정되어 있어 아래는 고치지 않았습니다. 모두 코드로만 확인했습니다.

| 항목 | 원본 | native |
| --- | --- | --- |
| 두 더하기 버튼의 hover 배경 | `tab-bar-add-menu.tsx` 9 `hover:bg-app-sidebar-item-hover hover:text-app-foreground rounded-sm`, `sidebar-add-project-menu.tsx` 17 `hover:bg-app-sidebar-item-hover rounded-md` | `shell.rs` `pane_tree`, `add_project_menu`: hover에 배경과 그림 색이 바뀌지 않음. 같은 rail의 설정 버튼은 배경이 있음 |
| 탭 줄의 빈 곳과 더하기 칸의 배경색 | `pane-tab-bar.tsx` 263, 281 `bg-tab-bar-background` | `shell.rs` `pane_tree`가 `tabBar.tabInactiveBackground`로 칠함. 내장 테마 47개 중 14개에서 두 색이 다름 |
| 더하기 칸의 우클릭 범위 | `pane-tab-bar.tsx` 278-286: 32x36 칸 전체 | 24x24 버튼만 |

## 7. 사용자 실기 항목

| 조작 | 기대 결과 |
| --- | --- |
| 파일 여러 개를 열고 탭 줄을 봄 | 제목 글자가 전보다 조금 작고(12px), 아이콘, 제목, 닫기 버튼이 한 줄에 놓임 |
| 고친 파일의 탭에 포인터를 올렸다 뗌 | 점과 닫기 그림이 같은 자리에서 바뀌고 탭의 폭은 그대로 |
| 탭 줄 오른쪽의 + | 오른쪽 끝에서 4px 떨어져 있고, 십자가 전보다 작고 끝이 둥긂 |
| 탭을 많이 열어 넘치게 함 | 탭이 + 버튼 칸 바로 앞에서 잘림 |
| 탭을 끎 | 포인터를 따라오는 탭의 글자 크기가 탭 줄과 같음 |
| 프로젝트 그룹을 만들고 rail을 봄 | 그룹 머리와 프로젝트, 프로젝트와 프로젝트, 더하기 버튼 사이의 간격이 모두 같음 |
| 그룹과 미분류 프로젝트가 함께 있을 때 | 구분선이 위아래로 같은 4px 간격을 두고 놓임 |
| rail의 + 를 눌러 메뉴를 엶 | 메뉴의 위끝이 버튼과 같고, 모든 항목의 글자가 같은 왼쪽에서 시작 |

## 8. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행 시점 |
| --- | --- | --- | --- | --- |
| 배율 1 화면의 rail 가운데 | 배율 1.0 모니터 | 27.5px은 정수 픽셀로 맞춰지며, headless로는 원본 브라우저의 반올림과 비교할 수 없음 | 낮음: 최대 0.5px | 원본과 픽셀을 대조할 때 |
| 변경된 탭의 실제 App 측정 | 실제 App에서 파일을 고친 상태 | UI 검사가 같은 `tab_face`를 변경, 고정, hover 상태로 잼 | 낮음 | 탭의 상태 연결을 바꿀 때 |
| 추가 메뉴의 실제 App 측정 | 최근 프로젝트가 있는 상태에서 메뉴를 엶 | UI 검사가 같은 함수를 재고, 기존 실제 App 검사 `실제_app_rail_추가메뉴는_…`이 메뉴를 열고 항목을 누름 | 낮음 | 메뉴 배치를 바꿀 때 |

## 9. 검증 명령과 결과

공통 인자는 `--manifest-path <crate>/Cargo.toml --locked --offline --target-dir …/targets/fix-desktop-20`입니다.

| 명령 | 종료 코드 | 결과 |
| --- | --- | --- |
| UI `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 0 | 1223 통과, 0 실패, 34 제외 |
| APP `cargo test --quiet --lib -- tab rail shell_layout --test-threads=2 --skip <휴지통 3개>` | 0 | 92 통과, 0 실패, 1415 제외 |
| APP `cargo test --quiet --lib -- file_loading welcome shell commands_tests auxiliary tooltip status_bar --test-threads=2 --skip <휴지통 3개>` | 0 | 111 통과, 0 실패, 1396 제외. 탭 줄과 rail 좌표를 쓰는 다른 화면의 검사 |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 0 | 통과 |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 0 | 첫 실행은 필요 없는 `&mut` 하나로 실패, 고친 뒤 통과. vendor crate 경고만 출력 |
| APP `cargo check --quiet --all-targets`(기본, `--features inspection` 각각) | 0 | 통과 |
| APP `cargo clippy --quiet --all-targets -- -D warnings` | 0 | 통과. vendor crate 경고만 출력 |
| UI·APP `cargo fmt -- --check` | 0 | 차이 없음 |

검사 수는 clippy 지적을 고친 최종 코드에서 다시 실행한 결과입니다. 새 문구를 추가하지 않아 string_audit는 실행하지 않았습니다. 앱 lib 전체 검사, UI `snippet_`와 `설치된_monaco` 검사는 지시 범위 밖이라 실행하지 않았습니다.

## 10. 범위 밖 파일을 바꾼 사유

| 파일 | 변경 | 사유 |
| --- | --- | --- |
| UI `lucide-icons.rs` | `Plus` 추가(기존 `resources/icons/plus.svg`) | 두 더하기 버튼이 원본과 같은 그림을 쓰기 위해 |
| UI `tests/workbench.rs` | 새 검사 모듈 선언, `assert_menu_items_without_icons` | 새 검사가 기존 하네스를 함께 쓰기 위해, 4.2절 |
| APP `domains/shell.rs` | 검사 모듈 선언 | 새 단언을 새 파일에 두기 위해 |

명령, 키맵, 단축키와 메뉴를 여닫는 코드는 바꾸지 않았습니다. 버그 문서는 `docs/bug/2026-12-22-native-sweep-tab-bar.md`와 `-rail-spacing.md` 두 개입니다. fix-desktop-11이 고친 검사 파일은 바꾸지 않았습니다.
