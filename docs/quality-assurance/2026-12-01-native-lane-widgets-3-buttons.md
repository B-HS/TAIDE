# widgets-3 lane 묶음 buttons 검증 기록

> 작성일: 2026-12-01 · lane: widgets-3(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/widgets-3`, 브랜치 `lane/widgets-3`, target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/widgets-3`)
> 근거: `docs/handoff/native-completion/16-remaining-commands-ui.md` 3.4절 68, 2.6절(공용 위젯 완료 기준) / 앞 묶음 `2026-11-30-native-lane-widgets-2-buttons-scroll.md` 5절 / lane 지시의 메인 채택 결정 (1)·(3)
> 시작 시 worktree에 미커밋 변경이 없었습니다(`git status` clean).

## 1. 대상 ID와 판정

| ID | 판정 | 요약 |
| --- | --- | --- |
| commands-ui-68 button | complete | `ui_button`에 고정 id API `show_with_id`와 내용을 호출자가 그리는 `paint_frame`을 더하고, 남은 소비 화면(settings 두 화면과 Picker 트리거, 미리보기 pdf·hwp·상태·지원 안 함, 터미널 재시작, git 커밋·저장소 만들기·Claude diff 바, 누락 원본 초안 저장, 열 수 없는 파일 외부 열기)을 모두 이 모듈로 옮김. 원본이 shadcn Button이 아닌 화면은 3.4절 목록. 소비 화면마다 대표 단언 1개 이상 |

메인 채택 결정 (3)(쓰이지 않던 Lucide 8종): 6종(ChevronLeft·ZoomIn·ZoomOut·FileWarning·FileQuestion·TableProperties)을 미리보기의 자체 path 그림 대신 레지스트리로 그려 단일 출처로 만들었습니다. 나머지 2종은 5절(삭제 대상 없음).

## 2. 원본 동작 근거

- `src/shared/ui/button.tsx` 7~35(`inline-flex items-center justify-center gap-2`, `border-box`라 outline의 1px border가 크기에 들어감, `has-[>svg]:px-*`, 아이콘 기본 `size-4`/xs·icon-xs `size-3`).
- 미리보기: `src/features/preview/pdf-preview.tsx` 141~200(헤더 `text-editor-foreground`, ghost icon-xs 4개 + `size-3.5` ChevronLeft·ChevronRight·ZoomOut·ZoomIn, 각 `disabled`), `hwp-preview.tsx` 133~156(ghost icon-xs 2개), `preview-status.tsx` 10~21(부모 `text-editor-foreground`, outline sm 글자만), `unsupported-preview.tsx` 13~25(부모 `text-app-sidebar-icon-default`, `FileQuestion size-10`, outline sm + `ExternalLink` 기본 `size-4`), 상태 아이콘 `FileWarning size-5`(pdf 131, hwp 116·125, spreadsheet 36, presentation 49), `TableProperties size-5`(spreadsheet 45·82).
- settings: `src/widgets/settings-view/settings-view.tsx` 181~184(outline xs + `FileJson size-3.5`), `settings-appearance-section.tsx` 60~72(테마 폴더 outline xs + `FolderOpen size-3.5`, 새 테마 outline xs), `settings-language-section.tsx` 38~41(outline xs + `FolderOpen size-3.5`), `settings-snippets-section.tsx` 20~26(관리 outline sm, 폴더 outline xs + `FolderOpen size-3.5`), `settings-keymap-section.tsx` 16(outline sm), `settings-notification-section.tsx` 116~123(outline xs + `ExternalLink`·`Bell size-3.5`), `settings-performance-section.tsx` 71~75, `agent-cli-status-row.tsx` 41~47, `agent-hooks-project-row.tsx` 50~61(모두 outline xs), `src/features/settings/lsp-server-status-list.tsx` 80(취소 ghost xs)·88·96(설치 outline xs)·158~165(명령 복사 ghost icon-xs + `Copy size-3`), `ai-provider-token-row.tsx` 50~55·`ai-omlx-row.tsx` 42~46(저장 outline xs, 해제 ghost xs), `sync-section.tsx` 61·91~99(outline xs, 해제 ghost xs + `XCircle size-3.5`), `remote-section.tsx` 93~98(발급 outline xs, 폐기 ghost xs + `XCircle size-3.5`), `remote-password-row.tsx` 55~60, `remote-allowed-hosts-row.tsx` 107, `src/widgets/plugin-manager/plugin-manager.tsx` 56~66·`plugin-install-button.tsx` 41(outline xs + `size-3.5` 아이콘), `vsix-import-dialog.tsx` 166~172(저장 default xs), `src/features/plugin/vsix-import-grammars-section.tsx` 36(outline xs), Picker 트리거 `font-picker.tsx` 48~61·`option-picker.tsx` 46~49·`language-picker.tsx` 39~42(`PopoverTrigger asChild` outline sm, 내용은 화면이 직접 배치).
- 터미널: `src/widgets/terminal-pane/terminal-session.tsx` 388~407(실패 `text-status-error`, 종료 `text-muted-foreground`, 재시작 outline sm).
- git·편집기: `src/features/git/commit-box.tsx` 78~80(default sm, 부모 flex-col이라 전체 폭), `src/widgets/git-panel/git-panel-container.tsx` 249~253(부모 `text-app-sidebar-icon-default`, outline sm), `src/widgets/claude-diff-pane/claude-diff-pane.tsx` 144~149(거절 outline xs, 수락 default xs), `src/widgets/editor-pane/editor-pane.tsx` 384~389(`text-status-error` 배너 안 outline xs), 399~410(`text-app-sidebar-icon-default` 안 outline xs).

## 3. 구현

### 3.1 공용 모듈 `UI/ui-button.rs`

- `show_with_id(ui, id, name, spec, tokens)`: 메인 채택 결정 (1). egui `Button`은 id를 받지 않아(`ui.next_auto_id()`) 같은 색·채움·투명도·shadow·focus 링 코드(`foreground`·`fill`·`add`·`paint_focus`)를 공유하면서 크기와 내용(아이콘·글자 가운데 정렬, `has-[>svg]` padding, gap)을 직접 계산해 `ui.interact(rect, id, click)`로 그립니다. `name`은 접근성 label(아이콘 버튼의 `aria-label`). 비활성은 `ui.disable()` + 50%.
- `paint_frame(ui, response, variant, color, tokens) -> Color32`: 내용을 화면이 직접 배치하는 `asChild` 트리거용. 채움(hover 전환), outline shadow·border, 키보드 focus 링을 `response.rect`에 그리고 내용 글자색(hover면 accent-foreground)을 돌려줍니다.
- `show` 수정 두 가지(근본 원인 수정):
    1. 아이콘 + 글자 버튼을 `Button::opt_image_and_text`(아이콘 atom 크기를 글꼴 높이로 제한) 대신 `Button::new((icon, text))`로 만들어 `size-3.5`(14px) 아이콘이 배치 폭에서 잘리지 않게 함. 이전에는 xs 버튼의 14px 아이콘 자리가 약 11.6px로 계산돼 아이콘이 padding·gap 쪽으로 1.2px씩 넘쳤습니다.
    2. 주변 visuals의 `expansion`·`bg_stroke` 폭이 egui `button_style`의 inner margin(`button_padding + expansion − bg_stroke.width`)에 섞여 화면마다 버튼 크기가 달라지던 문제: `show` 안에서만 다섯 상태의 `expansion = 0`, `bg_stroke = NONE`으로 두고 끝에 되돌림. 이제 상자 크기 = 내용 + size padding + outline border(원본 `border-box`). 고정 폭(`width`) 버튼은 atom 폭에서 outline border도 빼서 대화상자 footer 두 버튼 폭이 같게 유지됩니다(`Variant::border`).
- `UI/lucide-icons.rs`: `Lucide::ExternalLink` 추가(`resources/icons/external-link.svg`, 기존 `icons::Icon::ExternalLink`와 같은 파일). 지원 안 함 미리보기 버튼 아이콘을 path 대신 레지스트리로 그리기 위함.

### 3.2 settings(UI)

- `UI/settings-sections-view.rs`: `xs_button`·`xs_icon_button`이 `ui_button::show`(xs, 지역 `Variant`→`ui_button::Variant`, 아이콘 14px, 새로고침 회전 유지)를 호출. 호출부 21곳의 variant는 원본과 하나씩 대조해 모두 일치(2절). LSP 명령 복사는 ghost icon-xs + `Copy` 12px, VSIX 저장은 default xs. 쓰이지 않게 된 `XS_BUTTON_PADDING_X`·`XS_ICON_PADDING_X`·`XS_ICON_GAP`, `Appearance.primary_foreground` 삭제.
- `UI/settings-view.rs`: 설정 파일 열기·테마 폴더·언어 폴더·스니펫 폴더(outline xs + 14px 아이콘), 새 테마(outline xs), 스니펫 관리·키맵 편집기(outline sm)를 지역 `outline_xs`·`outline_sm`(색은 `Appearance.tokens`)으로. 언어 폴더 버튼에 원본 `FolderOpen` 아이콘을 넣고(`language`에 `icons` 인자 추가) inspection trace `settings.localesOpenFolder`를 남김. 언어 Picker 트리거는 `paint_frame`. 쓰이지 않게 된 `outline_buttons`, `SETTINGS_FILE_PADDING`·`SETTINGS_FILE_GAP`·`ACTION_BUTTON_*`·`SNIPPETS_FOLDER_*`, `Appearance.primary` 삭제.
- `UI/settings-code-view.rs`: 글꼴·옵션 Picker 공용 트리거를 `paint_frame`으로(쓰이지 않게 된 `code::Appearance.trigger_hover` 삭제).

### 3.3 앱(APP)

- `preview_pdf_surface.rs`: `Toolbar { locale, foreground, tooltips }::button(ui, id, key, icon, enabled)`(ghost icon-xs, `Lucide` 14px, 색 `editor.foreground` 상속, 고정 `control_id`, tooltip 그대로). 아이콘은 `ChevronLeft`·`ChevronRight`·`ZoomOut`·`ZoomIn`. path 그림과 `BUTTON_SIZE`·`ICON_VIEWBOX`·`ICON_STROKE`·`BUTTON_CORNER` 삭제.
- `preview_hwp_surface.rs`: 같은 `Toolbar`로 이전 페이지·다음 페이지. 지역 `button` 삭제.
- `preview_status.rs`: 외부 열기 버튼을 `show_with_id`(outline sm, 지원 안 함이면 `ExternalLink` 16px, 글자색은 부모 색: 지원 안 함 `appSidebar.iconDefault`, 그 밖 `editor.foreground`), 상태 아이콘을 `FileWarning`·`FileQuestion` 레지스트리로. `file_icon`과 path 상수 삭제.
- `preview_spreadsheet_surface.rs`: 빈 시트 아이콘을 `TableProperties` 레지스트리로.
- `terminal_surface.rs` `status`: 재시작을 outline sm + 상태 글자색 상속으로. `StatusColors`의 버튼 색 4개와 `STATUS_BUTTON_*` 삭제(검사 fixture 포함).
- `git-scm.rs`: 커밋(default sm, 전체 폭, `mounted_id("git-commit")`)과 저장소 만들기(outline sm, 기존 id)를 `button_at`(rect 안 `new_child`(`Layout::top_down(Align::Center)`, 8.1절) + `show_with_id`)으로. 쓰이지 않게 된 `BUTTON_PADDING_X`·`BUTTON_TEXT_SIZE`·`BUTTON_RADIUS`·`PRIMARY_HOVER_OPACITY`, `Appearance.button`·`primary`·`primary_foreground` 삭제.
- `git-claude-diff.rs` `bar`: 거절 outline xs·수락 default xs를 오른쪽 정렬 `new_child`에서 `show_with_id`(기존 id `("taide-claude-diff-choice", label)`, 기본 커서 유지). `Appearance`를 배경·테두리·상속 글자색 3개로 줄임.
- `domains/editor.rs`(버튼 호출부만): 원본 삭제 초안 "다른 이름으로 저장"을 outline xs + 오류색 상속으로.
- `file-loading.rs`: 열 수 없는 파일 "외부에서 열기"를 outline xs + `muted-foreground` 상속으로.

### 3.4 대상 아님(원본이 shadcn Button이 아님)

settings 목차(`SettingsToc`), 언어 Picker 목록 항목(cmdk), 셸 프로필 카드, 프롬프트 편집 연필·플러그인 제거 휴지통·허용 호스트 제거 X(`IconButton`), 상태 표시줄 글꼴 stepper(`src/features/window/font-size-stepper.tsx` 일반 `<button>`, native `APP/status-editor.rs`: 앞 묶음 QA가 적은 "status-editor = preview-status outline sm"은 잘못된 대응이고 실제 대응 파일은 `APP/preview_status.rs`), 탐색기 누락 루트 다시 열기(`explorer-panel.tsx` 217 밑줄 `<button>`), 검색 패널(TS가 `@shared/ui/button`을 쓰지 않음), git 패널의 머리·stash·행 버튼(`IconButton`·일반 버튼), AI 인라인 편집(`src/features/editor/ai-inline-edit.ts` DOM 위젯), Monaco 계열(유니코드 강조 배너, diff 전구 메뉴, 편집기 메뉴), toast 내부 버튼. `APP/git-graph.rs`는 앞 묶음에서 이미 `ui_button`(태그 대화상자)을 씁니다.

## 4. 원본과 다르게 둔 점(근거)

1. `show_with_id`의 키보드 활성화: egui `Button`은 vendored egui의 `register_button_keys`(Space 뗄 때 활성화)를 쓰지만 이 함수는 `pub(crate)`라 crate 밖에서 부를 수 없어, 고정 id 버튼은 일반 `interact`의 키 처리(Space·Enter 누를 때)를 씁니다. 옮기기 전 미리보기·git 버튼도 같은 처리였으므로 동작 변화는 없습니다.
2. Picker 트리거 focus 테두리: 옮기기 전에는 포인터 클릭 focus에도 `app.focusBorder` 테두리를 그렸으나 원본은 `focus-visible`만이므로 `paint_frame`은 키보드 focus일 때만 테두리·3px 링을 그립니다. hover 채움도 원본 `bg-accent`(`list.hoverBackground`)를 따릅니다(언어 트리거는 이전에 `appSidebar.itemHover`).
3. 누락 원본 초안 버튼 글자색은 같은 줄 라벨이 쓰는 `visuals.error_fg_color`(원본 `text-status-error`)를 상속합니다.

## 5. 남은 범위

- 68: 없음(완료 기준 2.6절 (a)(b)(c)). 실기 키보드 focus 링 픽셀은 배치 31.
- 메인 채택 결정 (3)의 남은 2종(둘 다 원본이 쓰므로 삭제 대상 아님):
    - `Type`: 원본 `src/features/window/status-bar.tsx` 2(글꼴 stepper 아이콘). native는 `APP/status-editor.rs` `paint_icon`이 path로 그립니다. 상태 표시줄은 동시 작업 중인 status-strings lane 소유라 이번에 바꾸지 않았습니다. 그 lane 병합 뒤 `paint_icon`을 `Lucide::Type`(편집기)·`Lucide::SquareTerminal`(터미널)로 바꾸면 단일 출처가 됩니다.
    - `Music`: 원본 `src/features/preview/audio-preview.tsx` 2. native 오디오 미리보기는 WKWebView HTML(`APP/preview_web_media.rs` 21 `AUDIO_TEMPLATE`의 인라인 SVG, `currentColor`)이고 Lucide 레지스트리는 egui texture만 만들므로 대체할 수 없습니다. 레지스트리 enum에는 egui 소비자가 없는 변형으로 남습니다(유지·삭제는 메인 판단).
- 삭제 대상으로 적을 변형: 없음(8종 모두 원본이 씀).

## 6. 범위 밖 파일 최소 수정과 사유

| 파일 | 소유 | 수정 | 사유 |
| --- | --- | --- | --- |
| `APP/terminal_surface.rs`, `APP/application-terminal-agent-tests.rs` | terminal-agent | `status` 재시작 버튼, 버튼 색 필드·fixture 삭제, 단언 1건 | 68 소비 화면(lane 지시) |
| `APP/git-scm.rs`, `APP/git-claude-diff.rs` | git | 커밋·저장소 만들기·수락/거절 버튼과 쓰이지 않게 된 색·상수 | 68 소비 화면(lane 지시, claude diff는 같은 원본 Button 소비자) |
| `APP/domains/editor.rs` | editor | 초안 저장 버튼 호출부 1곳(import 없이 블록 안 `use`) | 68 소비 화면. status 대입·상태 표시줄은 건드리지 않음 |
| `APP/file-loading.rs` | editor | 외부 열기 버튼, 단언 1건 | 68 소비 화면 |
| `APP/preview_*`, `APP/preview-tooltip-tests.rs`, `APP/application-preview-tests.rs` | preview | 버튼·아이콘 이전, 단언 2건 | 68 소비 화면, 메인 채택 결정 (1)·(3) |
| `UI/settings-*.rs`, `APP/application-settings-consumers-tests.rs` | settings | 버튼·트리거 이전, 단언 | 68 소비 화면 |
| `APP/application-missing-draft-tests.rs` | editor | `click_save`에 xs 글자 크기 단언 | 68 소비 화면 단언 |
| `APP/application-settings-interface-tests.rs` | settings | `실제_performance는_…`만 화면 높이 9000 → 9600(`resize`) | 원본 xs 높이(24px)로 테마·언어 폴더 버튼이 커져(이전 egui 기본 버튼은 더 낮음) 페이지 끝 성능 스냅샷 JSON이 9000px 화면 밖으로 밀림. 이 검사는 페이지 전체가 보이는 화면을 전제로 하므로 화면만 키움(단언 불변). 측정값과 9600의 근거는 8.4절 |

## 7. 검증(실제 실행 명령과 결과)

모든 cargo는 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/widgets-3`, 앱 lib은 `--test-threads=2`.

| 명령 | 결과 |
| --- | --- |
| UI `--features native-host,inspection --lib -- ui_button`(새 고정 id 검사 3건 작성 직후) | 8 passed(구현과 함께 작성해 실패 단계 없음) |
| 앱 `--lib -- preview_tooltip`(ghost icon-xs Lucide 단언 추가) | 1 passed |
| 앱 `--lib -- 실제_app_이미지_미리보기는`(outline sm + ExternalLink 단언) | 1 passed |
| UI `--lib -- settings ui_button lucide`(settings 이전 직후) | 68 passed |
| UI `--lib -- 설정_버튼은`(새 settings 단언) | 1차 실패: 아이콘 왼쪽 여백 5.8px(기대 7px). 원인 1: `Button::opt_image_and_text`가 아이콘 atom을 글꼴 높이로 제한. 원인 2: 주변 visuals의 `bg_stroke`·`expansion`이 egui `button_style` inner margin에 섞임. 두 원인을 `ui_button::show`에서 고친 뒤 1 passed(아이콘 위치는 이미지 픽셀 스냅 0.5px 허용) |
| UI `--lib`(전체) | 1차 302 passed, 3 failed(대화상자 footer 같은 폭 단언: 고정 폭에서 outline border를 빼지 않음) → `Variant::border` 반영 뒤 305 passed, paint_frame 검사 추가 뒤 최종 306 passed |
| UI `--test workbench --test conflict_banner --test settings-code-controls --test snippet-editor` | 52·2·1·18 passed |
| 앱 `--lib -- 실제_터미널_실행실패`(재시작 outline sm 단언) | 1 passed |
| 앱 `--lib -- preview settings_ git missing_draft file_loading string_audit keybinding theme_editor 터미널 welcome error_boundary open_path close_dialog dirty` + 휴지통 검사 3개 `--skip` | 321 passed, 1 failed(`실제_performance는_…`) → 단독 재실행도 실패(흔들림 아님, 6절 원인) → 화면 높이 조정 뒤 단독 1 passed |
| UI `cargo check --features native-host,inspection --all-targets` | 통과(경고는 기존 `tests/workbench.rs` `unused_mut`, vendor) |
| 앱 `cargo check --all-targets` | 통과(경고는 기존 vendor·`editor-code-actions.rs`·`zen.rs`·`application-inlay-hints-tests.rs` 등) |
| remote-web `cargo check --target wasm32-unknown-unknown --lib` | 통과(경고는 기존 `browser-editor.rs`·`browser-application.rs`) |
| UI·앱 `cargo fmt -- --check -l` | 이번 변경 파일만 차이(UI 3, 앱 5) → `cargo fmt` → 차이 없음, `git status`로 다른 파일 변경 없음 확인 |
| `Cargo.toml`·`Cargo.lock` | 변경 없음(`git status`) |

실행하지 않은 검사: UI `tests/snippet-parser.rs`·`snippet-session.rs`(worktree에 node_modules가 없어 oracle 실패, 이번 변경과 무관, 메인 병합 게이트), 앱 lib 필터 없는 전체(메인 병합 게이트), 앱 `--test explorer`·`--test explorer-delete`(탐색기·삭제 대화상자를 바꾸지 않음).

실제 앱 경로: 미리보기 `main.rs → NativeApplication → domains/preview.rs`(`preview_pdf_surface::show_with_tooltips` 861, `preview_hwp_surface::show_with_tooltips` 837, `preview_spreadsheet_surface::show` 904, `preview_status::show` 942·966). settings는 settings 탭 경로(`Views::show_with_host`). 터미널 `terminal_surface.rs` 3267 `status`. git `domains/git.rs`의 패널(`git_scm::show`)과 3032 `git_claude_diff::bar`. 편집기 `domains/editor.rs` 5643 누락 초안, 5667 `file_loading::show_refused`.

새 검사:

- UI: `ui_button::tests::{고정_id_버튼은_show와_같은_높이_채움_테두리_글자로_그리고_그_id로_응답한다, 고정_id_버튼은_hover_비활성_클릭과_키보드_포커스_링을_show와_같이_처리한다, 고정_id_icon_xs는_size_3_5_아이콘을_가운데에_부모_색으로_그리고_이름을_접근성_label로_쓴다, 아이콘과_글자_버튼은_show와_고정_id_모두_has_svg_padding과_gap에_아이콘_크기를_그대로_둔다, paint_frame은_트리거_rect에_outline_채움_테두리와_hover_accent와_키보드_링을_그리고_글자색을_돌려준다}`, `settings_view::sections_view::tests::설정_버튼은_원본_shadcn_outline_xs_sm과_size_3_5_아이콘으로_그린다`.
- 앱(기존 검사에 단언 추가): `preview_tooltip은_pdf4_hwp2의_actual_button_owner와_disabled_unmount를_보존한다`(14px Lucide 아이콘 가운데·editor.foreground 상속·비활성 50%, 채움 없음), `실제_app_이미지_미리보기는_…`(outline sm 채움·border, ExternalLink 16px가 `px-2.5`+border 위치, muted 상속, 14px 글자), `실제_터미널_실행실패_화면은_…`(실패·종료 두 화면의 재시작 outline sm, 상태색 상속), `실제_글꼴_picker는_…`(트리거 outline sm 채움·border), `file_loading::tests::실제_외부_열기_버튼은_…`(xs 높이), 누락 초안 `click_save`(xs 글자).
- 검사 순서: 새 단언은 대부분 구현 직후 작성해 처음부터 통과했습니다. settings 단언은 1차 실패로 `ui_button::show`의 두 결함을 찾았습니다.

## 8. 수정(widgets-3 리뷰 반영, 2026-12-01)

### 8.1 차단: 저장소 만들기 버튼 가운데 정렬 회귀(commands-ui-68)

- 확인: 실제 결함입니다. vendored egui `vendor/egui-input/src/layout.rs` `next_frame_ignore_wrap` 616~623행은 가로 레이아웃(`LeftToRight`)의 프레임을 `Align2([Align::LEFT, vertical_align])`로 놓고, 이어지는 `justify_and_align`도 프레임 폭이 위젯 폭과 같아 옮기지 않으므로 `with_main_align(Center)`가 가로 위치를 바꾸지 못합니다. 원본 `src/widgets/git-panel/git-panel-container.tsx` 247~253은 `flex-col items-center`(가로 가운데)이고, 옮기기 전 native도 `Rect::from_center_size(pos2(rect.center().x, ..))`로 가운데였습니다. 커밋 버튼은 폭이 행 전체라 드러나지 않았습니다.
- 재현(실패 먼저): `APP/application-git-base-tests.rs` `실제_app_비저장소_git_보기는_안내와_초기화_버튼을_보이고_init_결과를_toast로_알린다`에 "버튼 가운데 x = 안내문 가운데 x(안내문은 `halign Center`로 패널 가운데, 허용 1px)" 단언을 먼저 더해 실행 → 1 failed, 버튼 `[[56.0 428.5] - [214.8 460.5]]`(가운데 135.4) vs 패널 가운데 175.
- 수정: `APP/git-scm.rs` `button_at`의 자식 레이아웃을 `egui::Layout::top_down(egui::Align::Center)`로 바꿨습니다. 세로 레이아웃은 `horizontal_align() == Center`면 프레임을 가용 폭 전체로 잡고 위젯을 그 안에서 가로 가운데에 둡니다. 행 높이(`BUTTON_HEIGHT` 32) = `Size::Sm` 높이라 세로 위치는 같고, 전체 폭 커밋 버튼은 결과가 같습니다. private 함수라 "centered" `///` doc은 지웠습니다(04 문서 1.1절).
- 같은 검사에 더한 단언: 높이 32(sm), outline 채움 `tokens.background`·테두리 `BORDER_WIDTH` + `tokens.border`, 글자색 = 안내문 색(부모 `text-app-sidebar-icon-default` 상속, `Spec::color`). 수정 뒤 1 passed.

### 8.2 대표 단언 보강(과대 판정 반영)

1절의 "소비 화면마다 대표 단언 1개 이상"은 최초 보고 때 git 커밋·저장소 만들기·Claude diff 바에서 사실이 아니었습니다(기존 검사는 클릭·비활성만 확인). 이번에 세 화면에 크기·variant·정렬 단언을 더해 2.6절 기준을 채웠습니다.

- git 커밋(`src/features/git/commit-box.tsx` 78~80 default sm, 부모 flex-col이라 전체 폭): `APP/application-git-commit-tests.rs` `실제_app_커밋_박스는_…`에 높이 32, 메시지 입력을 감싸는 입력 틀 rect와 좌우 끝 일치(1px), 채움 `tokens.primary`, 글자색 `tokens.primary_foreground`.
- 저장소 만들기: 8.1절.
- Claude diff 바(`src/widgets/claude-diff-pane/claude-diff-pane.tsx` 144~149 거절 outline xs, 수락 default xs): `APP/application-git-claude-history-tests.rs` `실제_app_ide_open_diff는_claude_diff_탭을_열고_수정_쪽_편집_뒤_accept로_저장한다`에 두 버튼 높이 24, 같은 줄에서 거절이 수락 왼쪽, 수락 채움 primary, 거절 채움 background + border 테두리, 두 글자 12px.
- 이 두 화면의 단언은 구현 뒤 작성이라 처음부터 통과했습니다(실패 먼저는 8.1절 가운데 단언만).

### 8.3 리뷰 반박·정정·남긴 것

- 리뷰 반박: "`preview_status::Appearance`의 background·border는 더 이상 읽히지 않는다"는 사실이 아닙니다. `APP/preview_presentation_surface.rs` 109(`appearance.status.background`), `APP/preview_spreadsheet_surface.rs` 123(`status.background`)·233·262(`status.border`)가 계속 읽습니다. 두 필드를 지워 보니 E0609 4건으로 컴파일이 실패해 그대로 되돌렸습니다(최종 diff에 이 시도의 흔적 없음). 정리 대상이 아닙니다.
- `APP/search-panel.rs` `show_message`의 private `///` doc을 지웠습니다(04 문서 1.1절).
- `APP/domains/editor.rs` 누락 초안 버튼 블록 안 `use taide_native_ui::ui_button::{Size, Spec, Variant, show};`는 status-strings lane이 같은 파일을 동시에 고치므로 이번에도 두었습니다. 병합 뒤 파일 위쪽 import로 올리는 것은 메인 후속입니다.
- Lucide `Type`·`Music`: 5절 그대로(둘 다 원본이 써서 삭제 대상 아님). `Type`은 status-strings lane 병합 뒤 `APP/status-editor.rs` `paint_icon`을 레지스트리로 바꾸는 후속입니다.

### 8.4 performance 검사 화면 높이 9000 → 9600의 근거(측정)

- 측정 방법: `실제_performance는_…`에 임시 `eprintln!`을 넣어 읽기 뒤 painted 글자 rect를 출력하고(측정 뒤 제거, 최종 diff는 앞 실행의 `resize` 두 줄뿐), 같은 검사를 기본 화면으로도 돌렸습니다.
- 9600 화면, 비동기 section(LSP 서버 목록 등)이 모두 적재된 상태: 성능 section 제목 y=8870.4, 읽기 버튼 글자 y=8927.4, 스냅샷 JSON galley 위끝 y=8977, 아래끝 y=10363.
- 기본 9000 화면(`resize` 없음)에서는 실패합니다(이번에도 재현): 실패 메시지의 painted 목록에서 상태 표시줄 글자가 y=8978.5, 마지막 본문 글자가 "Native metrics" y=8959이고 JSON은 그려지지 않습니다. JSON 위끝(8977)이 본문 아래 경계 바로 아래라 잘립니다.
- 9000에서 한 번 통과한 실행은 성능 section 제목이 y=7362로 1508px 짧은 페이지(비동기 LSP 목록이 아직 적재되지 않음)였습니다. 이 검사는 페이지 높이가 비동기 적재 시점에 따라 달라지는 기존 흔들림이 있습니다.
- 이 lane에서 이 페이지 높이를 바꾼 곳: egui 기본 `ui.button`이던 새 테마·테마 폴더(한 줄)와 언어 폴더 버튼, 두 줄이 xs 24px가 됐습니다. UI·앱 src에 `interact_size` 전역 덮어쓰기가 없어(`grep -rln interact_size` = 편집기 markup·키바인딩 편집기 지역 설정뿐) 옛 높이는 egui 기본 `interact_size.y` 18px로 계산했고, 증가분은 약 12px(추정)입니다. 나머지 settings 버튼(`xs_button`·`xs_icon_button`·설정 파일·스니펫 폴더 24px, 스니펫 관리·키맵 32px)은 이전에도 같은 `min_size`라 높이가 같습니다. 즉 페이지는 수십 px 이하로 늘었고, 옛 기본 화면의 여유가 약 13px뿐이었습니다.
- 9600의 근거: 검사가 찾는 첫 span 항목(`"name": …, "count": 1,`)은 JSON 첫 몇 줄이라 JSON 위끝 + 약 100px(≈ 화면 9100)이면 충분하고, 나머지 약 500px는 다른 lane이 settings에 줄을 더해도 이 검사가 다시 경계에 걸리지 않게 둔 여유입니다. 단언은 바꾸지 않았습니다.

### 8.5 검증(이번 수정)

| 명령 | 결과 |
| --- | --- |
| 앱 `--lib -- 실제_app_비저장소_git_보기는 --test-threads=2`(가운데 단언만 추가, 수정 전) | 1 failed(8.1절 재현) |
| 같은 명령(수정 뒤) | 1 passed |
| UI `--features native-host,inspection --lib -- 아이콘_목록은_카탈로그가`(`AlwaysHidden` 한 줄을 잠시 뺀 상태) | 1 failed(scroll QA 8절, 검사가 숨김을 가려냄) → 되돌린 뒤 아래 행 |
| UI `--features native-host,inspection --lib -- project_display_dialog --test-threads=2` | 7 passed(새 검사 포함) |
| 앱 `--lib -- 실제_app_비저장소_git_보기는 실제_app_커밋_박스는 실제_app_ide_open_diff는 실제_performance는_주입_레지스트리가 string_audit --test-threads=2`(performance는 `resize` 없는 상태) | 5 passed, 1 failed(performance, 8.4절 기본 9000 재현) → `resize(9600)` 복원 |
| 앱 `--lib -- git 실제_performance는_주입_레지스트리가 --test-threads=2` + 휴지통 검사 3개 `--skip` | 141 passed |
| 앱 `cargo check --quiet --all-targets` | 통과(경고는 기존 vendor·`editor-code-actions.rs` `is_applying`·`zen.rs` 543·`application-inlay-hints-tests.rs` 288) |
| UI `cargo check --quiet --all-targets --features native-host,inspection` | 통과(경고는 기존 `tests/workbench.rs` 2203 `unused_mut`) |
| 앱·UI `cargo fmt -- --check -l` | 둘 다 차이 없음 |

실행하지 않은 검사: remote-web wasm check(이번 수정의 UI crate 변경은 `cfg(test)` 검사 파일뿐), UI `tests/snippet-*.rs`(node_modules 없음), 앱 필터 없는 전체(메인 병합 게이트).
