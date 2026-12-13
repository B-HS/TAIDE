# 2026-12-13 native lane fix-desktop-ui 3/3: layout (user-3, user-4)

lane `fix-desktop-ui`, worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-ui`(브랜치 `lane/fix-desktop-ui`, 시작 커밋 `da85431e`). 시작 시 앞 묶음(click·fonts)의 미커밋 변경이 있었고 그대로 두고 이어서 작업했습니다. 버그 문서: `docs/bug/2026-12-13-native-project-rail-border.md`, `docs/bug/2026-12-13-native-settings-sidebar-alignment.md`.

## 1. 판정 표

| id | 판정 | 고친 파일 | 검사 이름 |
| --- | --- | --- | --- |
| user-3 | fixed | `native/taide-native-ui/src/shell.rs`(`project_rail` 경계선 x 1줄) | UI `--test workbench` `프로젝트_rail_오른쪽_경계선은_원본_border_r처럼_rail_안_마지막_1px에_app_border로_그려_옆_탐색기_배경에_덮이지_않는다`, 실제 App `application::project_rail_tests::실제_app_rail_오른쪽_경계선은_테마_app_border로_rail_안_마지막_1px에_남고_옆_탐색기_배경에_덮이지_않는다` |
| user-4 | fixed | `native/taide-native-ui/src/settings-view.rs`(목차 버튼 배치, 상수 `TOC_ROW_PADDING_X`) | UI `--lib` `settings_view::sections_view::tests::목차_항목은_원본_text_left_px_3처럼_전체폭_행_왼쪽_12px에서_글자를_시작하고_선택과_hover에도_그대로다`, 실제 App `application::domains::settings::settings_consumers_tests::실제_목차_항목_글자는_원본_text_left_px_3처럼_192px_버튼_왼쪽_12px에서_시작한다` |

검사 파일: `native/taide-native-ui/tests/workbench.rs`, `native/taide-native-ui/src/settings-sections-view-tests.rs`, `native/taide-native-app/src/application-project-rail-tests.rs`, `native/taide-native-app/src/application-settings-consumers-tests.rs`(각각 끝 부근에 추가). 앱 crate의 소스 코드는 바꾸지 않았고 검사 파일만 더했습니다.

## 2. 원본 근거와 원인

### 2.1 user-3 프로젝트 rail 오른쪽 경계선

- 원본: `src/widgets/app-sidebar/app-sidebar.tsx` 153 `bg-app-sidebar-background border-app-border ... w-14 ... border-r`. border-box라 56px 폭 안 마지막 1px(x = 55~56)이 `app.border` 선입니다. `src/widgets/app-shell/app-shell.tsx` 192-205에서 `main`이 x = 56부터 시작합니다.
- native(수정 전): `shell.rs` `project_rail` 1198-1202 `vline(rect.right(), ..)`. 선 중심이 x = 56이라 egui 픽셀 맞춤(`round_line_segments_to_pixels` 기본 켬, `Stroke::round_center_to_pixel`) 뒤 배율 1에서 x = 56~57, 배율 2에서 55.5~56.5를 칠합니다. 그 뒤 `main_window`가 x = 56부터 slot을 그리고 탐색기 패널(`explorer_panel` 666-673 `Frame::NONE.fill(sidebar)`)·탐색기 머리·slot 헤더 배경이 선을 덮습니다.
- 색 토큰은 원본과 같음(`app.border`). 위치만 틀림.
- 언제부터: `40057316`(2026-10-06) 첫 체크포인트부터. 검토 구간 회귀 아님(버그 문서 "언제부터").

### 2.2 user-4 설정 목차 가운데 정렬

- 원본: `src/features/settings/settings-toc.tsx` 16-28 `nav w-48 flex-col gap-0.5`, 버튼 `rounded-md px-3 py-1.5 text-left text-xs font-medium`. `src/widgets/settings-view/settings-view.tsx` 177-196 페이지 `px-4 py-8`, `gap-8`.
- native(수정 전): `settings-view.rs` `View::paint` 963 `toc.add_sized([TOC_WIDTH, TOC_ROW_HEIGHT], button)`. `add_sized`는 `Layout::centered_and_justified`(`native/vendor/egui-input/src/ui.rs` 1542-1551)로 넣고, `Button`의 `AtomLayout`은 정렬 지정이 없으면 layout의 `horizontal_align()`을 써서(`atom_layout.rs` 341-343) 글자가 가운데에 놓입니다.
- 언제부터: `40057316`(2026-10-06)부터. 검토 구간 회귀 아님.

### 2.3 이력 확인(할 일 1·2)

- 두 결함 줄의 `git blame`은 모두 `40057316`입니다(`shell.rs` 1189-1202, `settings-view.rs` 931-972, 반복 대상만 `7797b716`).
- 검토 구간 62694902..3b5fdeef에서 두 파일을 바꾼 커밋: `9a10c051`(clippy 정리), `bf881429`(followups-5), `1ec9ad19`, `d0cebbd6`, `d9c41fdb`. `git log -G "vline\(|hline\(|add_sized\(|PROJECT_RAIL_WIDTH|body.min.x = rail" 62694902..3b5fdeef -- shell.rs settings-view.rs` 결과 없음.
- `9a10c051` diff 확인: `shell.rs`는 탭 메뉴 `if let` 합치기 1곳, `settings-view.rs`는 인자 묶기(`ViewContext`·`SwitchState`·`SectionOwner`)와 `Result<Output, Box<Output>>`뿐으로 배치 코드 변경이 없습니다. 회귀가 아니므로 "같은 커밋의 다른 배치 코드" 훑기는 해당하지 않고, 대신 같은 원인 후보를 5절에 적었습니다.

## 3. 실패 검사 → 통과 기록

### 3.1 user-3

UI 하네스(수정 전):

```
cargo test --quiet --manifest-path .../native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir .../targets/fix-desktop-ui --test workbench -- 프로젝트_rail_오른쪽_경계선은
panicked at tests/workbench.rs:3800:5:
[
    "ppp=1: columns Rangef { min: 56.0, max: 57.0 }",
    "ppp=1: covered by [[[56.0 28.0] - [667.5 52.0]], [[56.0 52.0] - [296.0 776.0]]]",
    "ppp=2: columns Rangef { min: 55.5, max: 56.5 }",
    "ppp=2: covered by [[[56.0 28.0] - [667.5 52.0]], [[56.0 52.0] - [296.0 776.0]]]",
]
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 76 filtered out
```

(덮는 사각형: slot 헤더 배경, 탐색기 패널 배경.)

실제 App(수정 전). 처음 판은 rail 글자만 기다려 slot 트리가 그려지기 전 프레임을 보았기에(덮는 사각형 없음) session에 `shell_slots` Leaf와 `focused_shell_slot`을 넣고 "x = 56에서 시작하는 불투명 사각형(옆 영역)이 그려질 때까지" 기다리게 고친 뒤 다시 실행했습니다.

```
cargo test --quiet --manifest-path .../native/taide-native-app/Cargo.toml --locked --offline --target-dir .../targets/fix-desktop-ui --lib -- 실제_app_rail_오른쪽_경계선은 --test-threads=2
panicked at src/application-project-rail-tests.rs:448:5:
[
    "ppp=1: columns Rangef { min: 56.0, max: 57.0 }",
    "ppp=1: covered by [[[56.0 28.0] - [296.0 676.0]], [[56.0 28.0] - [296.0 64.0]]]",
    "ppp=2: columns Rangef { min: 55.5, max: 56.5 }",
    "ppp=2: covered by [[[56.0 28.0] - [296.0 676.0]], [[56.0 28.0] - [296.0 64.0]]]",
]
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1418 filtered out
```

(덮는 사각형: 실제 탐색기 패널 배경과 탐색기 머리 배경.)

수정 뒤: UI `--test workbench -- rail` 15 passed(새 검사 포함 rail 검사 전부), 실제 App 두 새 검사 2 passed(4절).

### 3.2 user-4

UI 하네스(수정 전):

```
cargo test --quiet --manifest-path .../native/taide-native-ui/Cargo.toml --features native-host,inspection --locked --offline --target-dir .../targets/fix-desktop-ui --lib -- 목차_항목은_원본
panicked at src/settings-sections-view-tests.rs:2883:5:
[
    "Appearance: row [[16.0 80.0] - [208.0 108.0]], label left Some(80.0625)",
    "Language: row [[16.0 110.0] - [208.0 138.0]], label left Some(85.890625)",
    ... (14항목 모두, 글자 시작이 행 가운데 정렬 자리)
    "Performance: row [[16.0 470.0] - [208.0 498.0]], label left Some(46.03125)",
]
test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 488 filtered out
```

실제 App(수정 전):

```
cargo test --quiet --manifest-path .../native/taide-native-app/Cargo.toml --locked --offline --target-dir .../targets/fix-desktop-ui --lib -- 실제_app_rail_오른쪽_경계선은 실제_목차_항목_글자는 --test-threads=2
application::domains::settings::settings_consumers_tests::실제_목차_항목_글자는_… --- FAILED
[
    "Appearance: button [[313.0 144.0] - [505.0 172.0]], text [[375.0 151.0] - [443.0 165.0]]",
    ... (14항목 모두)
    "Performance diagnostics: button [[313.0 534.0] - [505.0 562.0]], text [[338.5 541.0] - [479.5 555.0]]",
]
```

첫 수정(`Layout::left_to_right(Align::Center)` + justify)은 그대로 실패했습니다(같은 출력). `left_to_right`의 기본 `main_align`이 `Align::Center`(`native/vendor/egui-input/src/layout.rs` 141-150)라서였고, `.with_main_align(Align::Min)`을 더해 통과했습니다: UI `--lib -- 목차` 4 passed(새 검사 + 기존 목차 검사 3건).

## 4. 검증 명령과 결과

| 명령(모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-ui`) | 결과 |
| --- | --- |
| 수정 전 UI 전체: `cargo test --quiet --no-fail-fast --manifest-path .../taide-native-ui/Cargo.toml --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` | 1015 passed, 0 failed(37 바이너리, lib 485) |
| 수정 뒤 UI 전체(같은 명령) | 1017 passed, 0 failed(lib 486, workbench 77; 새 검사 2건만큼 증가) |
| 수정 전 앱 lib 필터: `cargo test --quiet --manifest-path .../taide-native-app/Cargo.toml --lib -- project_rail_tests settings_view:: settings_consumers_tests --test-threads=2` | 31 passed, 0 failed |
| 수정 뒤 앱 lib 필터(같은 명령) | 4.1절 |
| `cargo check --quiet --all-targets --manifest-path .../taide-native-ui/Cargo.toml --features native-host,inspection` | 통과(벤더 egui 기존 deprecated 경고 1건만) |
| `cargo check --quiet --all-targets --manifest-path .../taide-native-app/Cargo.toml` | 통과(exit 0) |
| fmt 뒤 재실행: `cargo test --quiet --manifest-path .../taide-native-ui/Cargo.toml --features native-host,inspection --lib --test workbench -- 목차 rail` | lib 11 passed, workbench 15 passed |
| `cargo check --quiet --manifest-path .../native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 통과(exit 0, 바꾸지 않은 editor 파일들의 기존 경고만) |
| `cargo fmt --manifest-path .../taide-native-ui/Cargo.toml -- --check`, 앱 같은 명령 | 처음 새 검사 함수 머리 줄바꿈 차이 → `cargo fmt` 적용(바뀐 파일은 새 검사 3개 파일뿐) → `--check` 통과 |

- UI 전체 실행에서 빠진 것: `tests/snippet-parser.rs`·`snippet-session.rs`의 `snippet_`·`설치된_monaco_…` 검사(worktree에 `node_modules`가 없어 bun oracle이 실패, 이 lane 변경과 무관, 메인 병합 게이트에서 실행). `설치된_monaco의_실제_raw문법_ast와_escape_choice_변수_transform을_대조한다`는 이름이 `snippet_`로 시작하지 않아 첫 실행에서 실패해 `--skip 설치된_monaco`를 더했습니다(실패 원인 `Cannot find module '../../../../node_modules/monaco-editor/...'`).
- UI 전체 실행은 `cargo fmt` 적용 전 판에서 했습니다. fmt는 새 검사 2개 함수의 머리 줄바꿈과 실제 App 검사의 인자 줄바꿈만 바꿨습니다.
- `string_audit`: 사용자 문구를 추가하지 않아 실행하지 않았습니다.

### 4.1 수정 뒤 앱 lib 필터

- 같은 필터(`project_rail_tests settings_view:: settings_consumers_tests`, `--test-threads=2`): 33 passed, 0 failed, 1386 filtered out(수정 전 31 + 새 실제 App 검사 2). `cargo fmt` 적용 뒤 판에서 실행했습니다.
- 앱 crate 소스는 바꾸지 않았습니다(검사 파일 2개만 추가). 휴지통 검사는 이 필터에 들지 않습니다.

### 4.2 문서 갱신

- 기능표: shell-43(rail 전용 행이 없어 rail 구성 행 비고에 user-3), settings-3(user-4) 비고만 덧붙였습니다. 판정·상단 합계는 그대로입니다.
- 영역 문서 `10-remaining-shell.md`·`15-remaining-settings.md`·`03-architecture.md`에는 shell-43·settings-3 절이 없어(두 행 모두 complete로 남은 절 없음) 갱신 줄을 넣지 않았습니다.

## 5. 같은 원인 후보(이번에 고치지 않음)

### 5.1 선 중심을 영역 끝에 두고 이웃 영역이 그 뒤에 배경을 칠하는 곳(user-3과 같은 방식)

| 위치 | 상황 | 고치지 않은 이유 |
| --- | --- | --- |
| `shell.rs` `title_bar` 1079-1083 `hline(title.x_range(), title.bottom(), ..)` | 제목줄 하단선 중심이 본문 시작 y. 배율 1에서 본문 쪽(rail·slot 배경)으로 옮겨져 덮이고, 배율 2에서 절반이 덮일 수 있음. 원본 `app-shell.tsx` 179는 `border-tab-bar-tab-border border-b`로 색 토큰도 `tabBar.tabBorder`(native는 `app.border`) | 사용자 보고 밖, 원본 제목줄 높이(`TITLE_HEIGHT` 28이 border 포함인지)와 색 토큰 대조가 따로 필요 |
| `shell.rs` 상태바 714-718 `hline(status.x_range(), status.top(), ..)` | 상태바를 본문보다 먼저 그리므로 배율 2에서 위 절반이 본문 배경에 덮일 수 있음(배율 1은 픽셀 맞춤으로 상태바 안쪽) | 사용자 보고 밖, 원본 상태바 border 대조 필요 |

### 5.2 `add_sized`의 가운데 정렬을 받는 글자(user-4와 같은 원인)

| 위치 | 상황 | 고치지 않은 이유 |
| --- | --- | --- |
| `settings-view.rs` 1671 언어 선택 목록 항목 `add_sized([w, TOC_ROW_HEIGHT], Button)` | 원본 `language-picker.tsx` 57-60 `CommandItem`(`command.tsx` 112 `px-2`, 이름 `flex-1 truncate`)은 왼쪽 정렬 | 사용자 보고 밖, 목록 틀(`CommandGroup p-1`)·체크 위치 대조와 실패 검사가 따로 필요 |
| `settings-view.rs` 1493 사용자 테마 이름 `add_sized([w, 24], Label.truncate())` | `Label`은 `add_sized` 안에서 `halign = Center`(`label.rs` 251-253) | 같음 |
| `theme-editor.rs` 725·821 `add_sized(.., Label.truncate())` | 같음 | 같음, 이 묶음 파일 밖 |

### 5.3 목차의 남은 세부 차이

- 원본 버튼 `font-medium`, hover `bg-app-sidebar-item-hover hover:text-app-foreground`. native 목차는 보통 굵기이고 hover 때 배경·글자색이 바뀌지 않습니다(`fill`이 모든 상태를 덮음). 사용자 보고(가운데 정렬) 밖이라 이번에 바꾸지 않았습니다.

## 6. 사용자 실기 항목

| 조작 | 기대 결과 | 근거 |
| --- | --- | --- |
| 데스크톱 native(격리 데이터)에서 프로젝트 1개를 열고 rail과 탐색기 사이를 봄. 배율 1 외장 모니터와 Retina 둘 다 | rail 오른쪽 끝에 1px `app.border` 선이 위에서 아래까지 보임. 탐색기 배경이 선을 가리지 않음 | user-3, 검사는 도형 좌표와 egui 픽셀 맞춤 함수로 판정하고 실제 픽셀은 보지 않음 |
| slot을 2개로 나눔(slot 헤더가 보임) | slot 헤더 줄에서도 rail 선이 끊기지 않음 | user-3, UI 하네스에서 slot 헤더 배경이 덮던 것을 확인 |
| 설정 탭을 엶 | 목차 14항목 글자가 행 왼쪽 12px에서 시작(왼쪽 정렬). 선택 항목 배경은 행 전체 폭. hover해도 글자가 움직이지 않음 | user-4 |
| 원격 브라우저 클라이언트에서 같은 두 화면 | 위와 같음(원격도 같은 UI crate 코드를 씀) | 원격은 브라우저에서만 확인 가능 |

## 7. 테스트 부채

- 목차 버튼의 누름(Active) 상태 글자 위치는 검사하지 않았습니다. 같은 `expansion`·`bg_stroke` 설정이 모든 상태에 걸리므로 위험은 낮습니다. 필요해지는 때: 목차에 누름 상태 스타일을 더할 때.
- 경계선 판정은 egui `Stroke::round_center_to_pixel`과 `TessellationOptions::round_line_segments_to_pixels`가 켜져 있다는 가정에 기대고(검사가 옵션을 단언), 실제 래스터 픽셀은 보지 않습니다. 필요해지는 때: egui 버전을 올리거나 테셀레이션 옵션을 바꿀 때.

## 8. 리뷰 반영 수정 (2026-12-13)

- 차단·과대 판정 항목은 이 묶음에 없었습니다.
- 비차단(새 주석 금지 위반): `native/taide-native-ui/tests/workbench.rs`의 비공개 검사 보조 함수 `painted_columns`에 붙은 `///` 주석 2줄을 지우고, 이름을 `vertical_line_columns_after_pixel_snapping`으로 바꿔 의도를 이름에 담았습니다. 동작 변화는 없습니다.
- 비차단(실제 픽셀, 목차 `font-medium`·hover): 6절 사용자 실기 표와 5.3절에 이미 적혀 있어 바꾸지 않았습니다.
- 검증(모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-ui`): UI 전체 `cargo test --quiet --no-fail-fast --manifest-path .../taide-native-ui/Cargo.toml --features native-host,inspection -- --skip snippet_ --skip 설치된_monaco` → 1018 passed, 0 failed(workbench 77, lib 487; lib 증가 1은 click 묶음 리뷰 반영 검사). `cargo check --quiet --all-targets`(UI, `--features native-host,inspection`)와 `cargo fmt -- --check` 통과. 앱 lib 필터(`project_rail`·`settings` 포함, click QA 8.3절) 379 passed.
