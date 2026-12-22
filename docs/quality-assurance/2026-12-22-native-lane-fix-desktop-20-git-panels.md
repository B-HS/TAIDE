# 2026-12-22 native lane fix-desktop-20 1/4: git-panels

- 대상: g20-stash-commit-history-sweep, g20-git-hover-actions, g20-diff-failure-center, g20-graph-separator-keyboard, g20-divider-release-tests
- 약칭: UI = `native/taide-native-ui`, APP = `native/taide-native-app/src`, RRP = `node_modules/react-resizable-panels/dist/react-resizable-panels.js`(4.12.2)
- GUI는 실행하지 않았습니다. 화면은 모두 headless egui 하네스와 실제 `NativeApplication` 프레임으로 쟀습니다.

## 1. 판정 표

| ID | 판정 | 고친 곳 | 검사 |
| --- | --- | --- | --- |
| g20-stash-commit-history-sweep | fixed | UI `git-history.rs`, `git-commit-detail.rs`, `ui-dialog.rs` `drawer`, `git-scm.rs`(stash 머리 고정) | UI `git_scm::tests::sweep_tests`의 stash 3개, 커밋 상세 3개, 파일 이력 3개 |
| g20-git-hover-actions | fixed. 행 hover 동작은 확인(결함 없음), 구역 머리와 고정 머리는 결함 | UI `git-scm.rs` `header`, `List::header`, `change_list` | UI `변경_행_hover_동작은_…`, `구역_머리는_…`, `git_패널_머리의_내용은_…`, `고정된_구역_머리_위의_포인터는_…` |
| g20-diff-failure-center | fixed. 목록 안내가 가운데여야 한다는 가정은 원본과 달라 반박, 고른 커밋의 diff 실패는 결함 | APP `domains/git.rs` `show_git_file_history`, UI `ui-dialog.rs` `drawer` | APP `실제_app_파일_이력에서_고른_커밋의_diff가_실패하면_…` |
| g20-graph-separator-keyboard | fixed | UI `git-scm.rs` `graph_separator`, `graph_layout`, `keyboard_graph_height` | UI `그래프_분리선은_…` 2개, APP `실제_app_그래프_분리선은_누르기만_하면_…` |
| g20-divider-release-tests | fixed. 그래프 분리선만 결함(초점·화살표 없음), 나머지 셋은 확인(결함 없음) | 검사만 추가(그래프는 위 행의 수정) | APP `application-shell-dividers-release-tests.rs` 3개, `실제_app_그래프_분리선은_끌었다_놓으면_…` |

## 2. 고치기 전후 통과 수

| 묶음 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| UI `sweep_tests` | 14개 중 5 통과, 9 실패 | 15개 모두 통과(1개는 고치면서 추가, 4.3절) |
| APP 새 검사(`panels_tests` 3, `shell_dividers_release_tests` 3) | 6개 중 3 통과, 3 실패 | 6개 모두 통과 |
| UI 전체(`--skip snippet_ --skip 설치된_monaco`) | 1195 통과, 0 실패 | 1210 통과, 0 실패 |
| APP lib `git shell_dividers auxiliary problems` | 195 통과, 0 실패 | 201 통과, 0 실패 |

## 3. 화면별 원본 규칙과 잰 대상

UI 검사는 `pixels_per_point` 2.0에서 허용 오차 0.3px로 쟀습니다. `button_audit`의 허용 오차는 0.5px이라 테두리 1px 때문에 생기는 0.5px 어긋남을 잡지 못하기 때문입니다.

| 화면 | 원본 규칙(파일·줄) | 잰 대상 | 결과 |
| --- | --- | --- | --- |
| stash 행 | `stash-list.tsx` 29-51: `flex items-center gap-1.5 px-2 py-1 text-xs`, Apply `px-1.5 py-0.5`(20px), Drop `p-1` + 14px 아이콘(22px) | 폭 240·360, 진행 중 여부 2가지, 버튼 16 | 확인(결함 없음). Apply와 Drop의 높이가 2px 다른 것은 원본도 같습니다 |
| 커밋 상세 제목·닫기·파일 행 | `commit-detail-panel.tsx` 83-126: 행 `h-6 px-2 gap-1.5`, 닫기 `size-5` | 대상 8 | 확인(결함 없음) |
| 커밋 상세 "변경된 파일" 머리 | 같은 파일 91: `text-[11px] font-semibold tracking-wide uppercase` | 글 1 | 결함: 자간 0 → 0.275px |
| 커밋 상세 실패·로딩 | 같은 파일 95-96: `px-2 py-1.5 text-xs`(왼쪽) | 안내 2 | 확인(결함 없음). 가운데가 아니라 왼쪽 28px 줄입니다 |
| 파일 이력 머리 | `file-history-panel.tsx` 54: `h-9 border-b gap-1.5 px-2` | 버튼 3과 제목 | 결함: 가운데 18 → 17.5 |
| 파일 이력 항목 | 같은 파일 101-103: `h-10 flex-col justify-center gap-0.5 px-2 text-xs`, 메타 `text-[10px]` | 행 3(요약 3, 메타 9) | 결함: 행 간격 43 → 40, 요약 가운데 13.25 → 12.33, 메타 28 → 29 |
| 파일 이력 목록 실패·로딩·빈 안내 | 같은 파일 87-90: `px-2 py-2 text-xs`(왼쪽) | 안내 3 | 확인(결함 없음). 왼쪽 32px 줄입니다 |
| 파일 이력 상자 | 같은 파일 52 `top-0 right-0 h-full w-96 p-0`, `dialog.tsx` 74 `border` | 상자 1 | 결함: 386x802 → 384x800 |
| 고른 커밋의 diff 로딩·실패 | `commit-file-diff.tsx` 37, 45: `bg-editor-background`, 실패는 `items-center justify-center text-sm` | 본문 배경 2, 안내 1 | 결함: 배경 없음, 안내가 가운데에서 (-1, 1) 벗어남 |
| 변경 행 hover 동작 | `status-row-item.tsx` 59-104: `h-6 gap-1.5 px-2`, 동작 `size-4 gap-0.5`, 아이콘 `size-3`, hover면 상태 글자를 숨기고 글을 줄임 | 동작 20(Staged·Changes 구역, 짧은 경로와 긴 경로, 폭 240·360) | 확인(결함 없음). 경로는 덮이지 않고 줄어듭니다 |
| 구역 머리와 hover 동작 | `git-section-header.tsx` 88-120: `sticky top-0 z-10 h-6 items-center gap-1.5 border-t px-2 text-[11px] tracking-wide`, 동작 `size-4` | 내용 28(폭 240·360) | 결함: 테두리가 상자 경계에 걸침, 가운데 12 → 12.5, 자간 0 → 0.275px |
| git 패널 머리 | `git-panel.tsx` 496: `h-8 border-b` | 머리 내용 전체 | 결함: 가운데 16 → 15.5 |
| 고정된 구역 머리 | `git-panel.tsx` 565-567, `git-section-header.tsx` 98 | hover 2경우 | 결함: 머리 아래에 깔린 행 동작 2개와 다른 머리 동작까지 함께 hover |
| 내려간 stash 구역 머리 | `git-panel.tsx` 632-644의 `GitSectionHeader`(`sticky top-0`) | stash 40개를 내린 상태 | 결함: 머리가 고정되지 않고 화면 밖으로 나감 |

## 4. 실패 → 통과 기록

### 4.1 UI 검사

| 검사 | 고치기 전 실패 |
| --- | --- |
| `git_패널_머리의_내용은_…` | 가운데 16, 원본 15.5 |
| `구역_머리는_…` | `border-t is not the first pixel of the box`, 가운데 157(원본 157.5), `letter spacing: 0 instead of 0.275` |
| `고정된_구역_머리_위의_포인터는_…` | `staged=0: 2 row actions and 1 header actions`, `staged=2: 0 row actions and 2 header actions` |
| `stash_구역_머리는_원본_sticky_top_0처럼_…` | `no Stash header`(머리가 화면 밖) |
| `커밋_상세의_파일_머리_글자는_…` | 자간 0(원본 0.275) |
| `파일_이력_머리는_…` | 가운데 18(원본 17.5) |
| `파일_이력_항목은_…` | 둘째 행 위끝 79(원본 76), 셋째 122(원본 116), 요약 13.25(12.33), 메타 28(29) |
| `그래프_분리선은_누르면_초점을_얻고_…` | 초점 없음, 움직이지 않은 누름이 높이 240을 기록, 접근성 값 없음 |
| `그래프_분리선은_화살표로_조절하는_동안_…` | 화살표가 변경 목록의 초점을 옮김 |

### 4.2 실제 App 검사

| 검사 | 고치기 전 실패 |
| --- | --- |
| `실제_app_그래프_분리선은_누르기만_하면_…` | 누르기만 해도 저장 대기가 생김, 초점 없음, ArrowUp·End 무동작 |
| `실제_app_그래프_분리선은_끌었다_놓으면_…` | 놓은 뒤 색 단언은 통과, 초점 없음, ArrowUp 무동작 |
| `실제_app_파일_이력에서_고른_커밋의_diff가_실패하면_…` | 행 간격 43, 상자 [894, 0]~[1280, 802], 로딩·실패에 편집기 배경 없음, 안내가 가운데에서 (-1, 1) 벗어남 |

### 4.3 고친 뒤에 바꾼 검사

- `stash_구역은_원본_dom_순서처럼_tab이_…`는 수정과 함께 추가했습니다. stash 머리를 행보다 나중에 그리는 첫 구현이 Tab 순서를 바꿀 수 있어 그리는 순서를 되돌리면서 넣은 회귀 방지 검사이고, 실패한 기록은 없습니다.
- 새 App 검사 두 개는 제품을 고친 뒤 첫 실행에서 대기 조건 때문에 실패했습니다. 이력 검사는 대화상자가 열리는 움직임이 끝난 뒤에 재도록, 키보드 검사는 저장 대기가 비었는지가 아니라 설정 값이 실제로 바뀌었는지를 기다리도록 고쳤습니다. 단언은 그대로입니다. 제품 코드를 되돌리지 않는 규칙 때문에 바뀐 대기 조건으로 고치기 전 코드를 다시 실행하지는 않았습니다.
- **기존 검사의 기대값 하나를 바꿨습니다.** `application-git-header-tests.rs`의 `실제_app_브랜치_스위처는_…`는 팝오버 위끝이 `버튼 아래끝 + 4`와 0.5px 미만으로 다른지 보았습니다. 머리의 가운데를 15.5로 고치면서 버튼 아래끝이 25.5가 되었고, 팝오버는 정수 픽셀 30에 놓여 차이가 정확히 0.5px이 되었습니다. 원본도 `@floating-ui/react-dom` `roundByDPR`(`floating-ui.react-dom.mjs` 70-73, 213-214)로 `Math.round(29.5) = 30`에 놓으므로, 기대값을 "배율에 맞춰 반올림한 `버튼 아래끝 + 4`"로 바꿨습니다. 허용 오차 0.5px은 그대로입니다. 검토가 필요한 변경이라 따로 적습니다.

## 5. 그래프 분리선 키보드 규칙

원본은 `git-panel.tsx` 649의 `PaneSeparator`이고, 동작은 RRP가 정합니다. 그래프 패널은 `minSize=120 collapsible collapsedSize=24`입니다.

| 조작 | 원본 근거 | native |
| --- | --- | --- |
| 주 버튼 누름 | RRP 1177-1199 | 분리선이 초점을 얻음 |
| ArrowUp / ArrowDown | RRP 1114-1176 | 그래프 높이를 전체의 5%만큼 늘림 / 줄임 |
| Home / End | 같은 곳 | 그래프 최대 / 접힘 |
| 최소 높이에서 줄임, 접힘에서 늘림 | RRP 665-722 | 한 번에 접힘(24) / 한 번에 최소(120) 이상으로 펼침 |
| Enter, ArrowLeft, ArrowRight, F6 | RRP 1114-1176 | 크기는 그대로이고 입력만 소비. Enter는 첫 패널(변경 목록)이 collapsible이 아니라 원본도 무동작 |
| 기록 | `git-panel.tsx` 320-333, RRP 1613 | 배치가 달라졌을 때만 기록. 높이는 120ms 뒤 `gitGraphPanelSizePx`, 접힘 변화는 접힘만 기록 |
| 접근성 | RRP 2094-2132, 2211-2216 | `controls` = 변경 목록, 가로 방향, 값 = 변경 목록의 비율(%), 최소 0, 최대 = 그래프가 접혔을 때의 비율 |

## 6. 분리선별 놓은 뒤 검사

`release_findings`에 화면 정보(`Surface`: 축, viewport, 그리는 함수)를 받는 매개변수를 더해 같은 단언을 쓰게 했습니다. 경우는 선에서 떨어져 끌기, 선 위에서 끌기, 크기 한계 너머에서 놓기의 세 가지이고, 놓은 프레임부터 repaint가 끝날 때까지 색을 확인한 뒤 초점, 화살표 조절, 포인터를 치운 뒤의 색을 봅니다.

| 분리선 | 결과 |
| --- | --- |
| 편집기 pane 분할선 | 확인(결함 없음) |
| Problems 위 분리선 | 확인(결함 없음) |
| 보조 창 탐색기 분리선 | 확인(결함 없음) |
| Git 그래프 분리선 | 색은 결함 없음, 초점과 화살표 조절은 결함 → 고침 |

## 7. 원본과 다르게 둔 점

- 그래프 분리선 더블클릭은 구현하지 않았습니다. 원본(RRP 1015-1033)은 저장 높이로 되돌리지만 사용자 조작으로 기록하지 않습니다. 그래서 펼친 상태에서는 거의 변화가 없고, 접힌 상태에서는 화면만 벌어지고 접힘 기록이 그대로 남습니다. 원본 결함이라 재현하지 않았습니다.
- 원본 keydown은 보조 키를 보지 않지만 native는 ⌘·⌃를 함께 누른 화살표를 분리선이 받지 않습니다. 사이드바와 Problems 분리선(`shell.rs` `consume_key(Modifiers::NONE, …)`)과 같은 기존 규칙입니다.
- F6으로 다른 분리선에 초점을 옮기는 동작은 없습니다. 원본의 이 그룹에는 분리선이 하나뿐이라 초점이 자기 자신에게 돌아오므로 결과가 같습니다.

## 8. 사용자 실기 항목

| 조작 | 기대 결과 |
| --- | --- |
| Git 패널에서 변경 목록과 그래프 사이 분리선을 한 번 누르고 ↑/↓ | 그래프 높이가 조금씩 바뀌고 변경 목록의 선택은 움직이지 않음 |
| 이어서 End, ↑ | 그래프가 머리만 남게 접힘, 다시 펼쳐짐 |
| 크기를 바꾼 뒤 앱을 다시 실행 | 바꾼 높이와 접힘 상태가 그대로 |
| 분리선을 누르기만 하고 놓음 | 높이가 바뀌지 않음 |
| 변경 파일이 많은 저장소에서 목록을 내리고 붙어 있는 구역 머리에 포인터를 올림 | 그 머리의 동작 버튼만 나타나고 아래에 깔린 행은 반응하지 않음 |
| stash를 펼쳐 목록을 내림 | "Stash" 머리가 목록 위에 붙어 있음 |
| 탐색기 메뉴로 파일 이력을 열고 커밋을 고름 | 항목 사이에 빈틈이 없고, 본문은 편집기 배경색 |
| VoiceOver로 그래프 분리선에 초점 | 크기 조절 손잡이와 비율 값을 읽음 |

## 9. 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행 시점 |
| --- | --- | --- | --- | --- |
| 고정 머리와 stash 머리의 실제 App 검사 | 변경 파일이나 stash가 화면보다 많은 저장소 | UI 검사가 같은 그리기 함수를 직접 잼 | 낮음 | `change_list`의 스크롤 구조를 바꿀 때 |
| 1배 화면에서 0.5px 가운데의 실제 모양 | 배율 1.0 모니터 | headless로는 픽셀 반올림 결과를 원본 화면과 비교할 수 없음 | 낮음: 최대 0.5px | 원본과 픽셀을 대조할 때 |
| 충돌(Merge) 구역의 행 hover 동작 측정 | 충돌 중인 파일이 있는 저장소 | Staged·Changes와 같은 그리기 함수이고 동작은 "파일 열기" 하나뿐임 | 낮음 | 행 동작 배치를 바꿀 때 |

## 10. 검증 명령과 결과

공통 인자는 `--manifest-path <crate>/Cargo.toml --locked --offline --target-dir …/targets/fix-desktop-20`입니다.

| 명령 | 종료 코드 | 결과 |
| --- | --- | --- |
| UI `cargo test --quiet --features native-host,inspection --no-fail-fast -- --skip snippet_ --skip 설치된_monaco` | 0 | 1210 통과, 0 실패, 34 제외 |
| APP `cargo test --quiet --lib git shell_dividers auxiliary problems -- --test-threads=2` | 0 | 201 통과, 0 실패, 1302 제외 |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 0 | 통과 |
| UI `cargo clippy --quiet --all-targets --features native-host,inspection -- -D warnings` | 0 | 통과. vendor crate 경고만 출력 |
| APP `cargo check --quiet --all-targets` | 0 | 통과 |
| APP `cargo check --quiet --all-targets --features inspection` | 0 | 통과 |
| APP `cargo clippy --quiet --all-targets -- -D warnings`(기본, `--features inspection` 각각) | 0 | 통과. vendor crate 경고만 출력 |
| UI·APP `cargo fmt -- --check` | 0 | 차이 없음 |

새 문구를 추가하지 않아 string_audit는 실행하지 않았습니다. 앱 lib 전체 검사도 지시 범위 밖이라 실행하지 않았습니다.

## 11. 범위 밖 파일을 바꾼 사유

| 파일 | 변경 | 사유 |
| --- | --- | --- |
| `APP/domains/shell.rs` | 검사 모듈 선언, `shell_dividers_tests` 공개 범위 | 새 검사 파일이 기존 단언을 함께 씀 |
| `APP/application-shell-dividers-tests.rs` | `release_findings` 매개변수, 도우미 공개 범위 | 세로 분리선과 보조 창에도 같은 단언을 적용 |
| `APP/application-shell-layout-tests.rs`, `application-auxiliary-window-tests.rs` | 도우미 공개 범위 | 두 slot, 보조 창 화면을 다시 만들지 않기 위해 |
| `APP/application-git-header-tests.rs` | 팝오버 기대 위치 | 4.3절 |

fix-desktop-11이 고친 검사 파일은 바꾸지 않았습니다.

## 12. 수정(리뷰 반영): 붙은 stash 머리로 키보드 이동

리뷰의 비차단 지적입니다. stash 목록을 내려 머리가 위에 붙은 상태에서 그래프 머리에 초점을 두고 ↑를 누르면, 목록이 머리의 원래 자리로 되돌아 스크롤했습니다. 이 lane이 머리를 붙이면서 생긴 결함입니다. 원본은 stash 머리로 갈 때 스크롤을 요청하지 않고 초점만 줍니다(`git-panel.tsx` 367-374의 `moveRovingFocus`는 변경 목록의 항목에서만 `scrollToIndex`를 부름). 붙은 머리는 이미 보이므로 브라우저도 스크롤하지 않습니다.

`git-scm.rs` `change_list`가 스크롤할 자리로 머리가 실제로 그려지는 자리를 씁니다. 머리가 화면 아래에 있을 때는 전처럼 보이는 데까지 스크롤합니다.

| 검사 | 고치기 전 실패 |
| --- | --- |
| UI `목록_위에_붙은_stash_머리로_그래프_머리에서_위_화살표로_가면_원본처럼_스크롤하지_않고_초점만_옮긴다` | 초점은 옮겨졌지만 stash 행이 18px 밀림(첫 Apply 14 → 32) |

통과 수는 `2026-12-22-native-lane-fix-desktop-20-overlays.md` 11.3절에 함께 적었습니다.
