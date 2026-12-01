# followups-2 lane: 작은 정리 4건 (2026-12-01, 묶음키 cleanups)

## 1. 대상

- 기능 행 판정 변경 없음(대상 ID 없음). 근거: lane 지시 3/3, `docs/quality-assurance/2026-11-30-native-gate-fix-and-cargo-layout.md` 6절, widgets-3 리뷰 지적, status-strings lane QA(`2026-12-01-native-lane-status-strings-shell-domains.md` 4.2절·7절 4번, `2026-12-01-native-lane-status-strings-editor-field.md` 8.3절).
- 이 묶음을 시작할 때 작업 트리에는 앞 묶음(ai-completion-race, startup-outline-flake)의 변경과 함께 이 묶음 4건의 코드가 이미 들어 있었습니다(QA 문서는 없음). 앞 작업자의 변경으로 보고 유지했고, 이번 작업은 각 건의 원본 대조, 변경 전 실패 확인(3번), fmt 위반 1곳 수정, 검증, 문서화입니다.

| 번호 | 내용 | 파일 |
| --- | --- | --- |
| 1 | 누락 원본 초안 버튼 블록 안의 `use taide_native_ui::ui_button::{Size, Spec, Variant, show};`를 파일 위쪽 import로 이동 | `native/taide-native-app/src/domains/editor.rs` |
| 2 | 상태 표시줄 글꼴 stepper의 Type·SquareTerminal 아이콘을 자체 path에서 UI crate Lucide 레지스트리로 교체 | `native/taide-native-app/src/status-editor.rs` |
| 3 | `finish_explorer`의 그리기 오류가 고정 문구로만 기록되던 것을 오류 종류가 남도록 수정 | `native/taide-native-app/src/domains/explorer_search.rs`, `domains/git.rs`, `explorer_clipboard_owners.rs`(검사 seam), `application-failure-log-tests.rs` |
| 4 | file-log 검사가 실패해도 임시 디렉터리를 남기지 않게 수정 | `native/taide-native-app/src/file-log-tests.rs` |

## 2. 원본 근거

- 2번: 원본 `src/features/window/status-bar.tsx` 176-191행이 `FontSizeStepper`에 `<Type className='size-3' />`, `<SquareTerminal className='size-3' />`를 넘기고, `src/features/window/font-size-stepper.tsx` 25행이 아이콘을 `text-app-sidebar-icon-default flex size-3.5` span에 둡니다. 아이콘 12px(`ICON_SIZE`), 슬롯 14px(`ICON_SLOT`), 색 `appSidebar.iconDefault`(`Appearance.muted`)는 native가 이미 같은 값이었고 이번에 형상 출처만 레지스트리로 바꿨습니다. 레지스트리 SVG(`native/taide-native-app/resources/icons/type.svg`, `square-terminal.svg`)의 path·rect는 `node_modules/lucide-react/dist/esm/icons/{type,square-terminal}.mjs`(v1.28.0) `__iconNode`와 같습니다.
- 3번: 이 로그는 TS 대응이 없는 native 내부 실패(클립보드 owner mount, 사이드바 전환, 검색·아웃라인·트리 아이콘, git 보기 그리기)입니다. 16 문서 commands-ui-96 (d) 1번 규칙대로 로그 문구에는 오류 종류(`error.kind()`)만 남기고 경로·본문은 넣지 않습니다. 같은 파일의 `native explorer icons failed: {:?}`와 상태 표시줄 `native status bar failed: {kind:?}`(`application.rs` 2857-2860)가 같은 형식입니다.
- 1·4번: 원본 동작과 무관한 코드 정리입니다.

## 3. 구현

1. `domains/editor.rs` 20행 `use taide_native_ui::ui_button::{self, Size, Spec, Variant};`, 블록 안 import 삭제, 호출은 `ui_button::show(...)`(5712행). 앱 crate의 기존 패턴(`git-scm.rs`, `git-claude-diff.rs`, `preview_status.rs`, `file-loading.rs`, `preview_pdf_surface.rs`)과 같게 `self`로 모듈을 들이고 `show`는 한정 호출합니다. 파일 안 다른 `show` 호출(`conflict_banner::show`, `editor_find_widget::show` 등)과 이름이 섞이지 않게 하려는 선택입니다.
2. `status-editor.rs` `paint_icon`(150-161행): `Target::Editor` → `Lucide::Type`, `Target::Terminal` → `Lucide::SquareTerminal`을 `lucide_icons::paint`로 그리고, 쓰이지 않게 된 `TERMINAL_CORNER_RADIUS`·`TYPE_CURVE_CONTROL` 상수를 지웠습니다. `ICON_VIEWBOX`·`ICON_STROKE`·`Stroke`는 +/- 버튼 path가 계속 씁니다.
3. `ExplorerRegion.errors`를 `Vec<String>`에서 `Vec<AppErrorKind>`로 바꾸고, 채우는 7곳(`explorer_search.rs` 1645·1700·1770·1850·1884·1945, `git.rs` 3210 `show_git_view`)이 `error.kind()`를 넣습니다. `finish_explorer`(2055-2058행)는 종류마다 `native explorer view failed: {kind:?}`를 `FailureLog`에 남깁니다. `FailureLog::warn`이 같은 문구를 한 번만 기록하므로 매 frame 반복되는 실패도 한 줄입니다. 검사용으로 `ClipboardOwners::exhausted`(`#[cfg(test)]`, serial이 `u64::MAX`라 다음 mount가 `Internal`로 실패)를 더했습니다.
4. `file-log-tests.rs`: 변경 전 `scratch()`는 `PathBuf`를 돌려주고 두 검사가 마지막 줄 `std::fs::remove_dir_all(root).unwrap()`로 지웠으므로, 그 앞의 단언이 실패하면 `taide-native-file-log-<uuid>` 디렉터리가 남았습니다. `Scratch(PathBuf)` + `Drop`(`remove_dir_all`)으로 바꿔 panic unwind에서도 지우고 마지막 줄 정리를 없앴습니다. 같은 crate의 `status-editor.rs` 검사 `Directory` guard와 같은 형태입니다.

## 4. 검증

| 명령 | 결과 |
| --- | --- |
| (3번 변경 전 상태로 소비부만 임시 복원) `cargo test --quiet --manifest-path native/taide-native-app/Cargo.toml --lib ... -- 실제_app_탐색기_영역_그리기_실패는_오류_종류만_한_번_기록한다 --test-threads=2` | 1 실패(기대대로): `left: ["native explorer view failed"]`, `right: ["native explorer view failed: Internal"]`. 복원은 되돌림 |
| `cargo test ... --lib -- failure_log_tests status_editor:: file_log:: --test-threads=2` | 17 통과(failure_log_tests 8, file_log 5, status_editor 4) |
| fmt 수정 뒤 `cargo test ... --lib -- status_editor:: --test-threads=2` | 4 통과 |
| `cargo test ... --lib -- string_audit --test-threads=2` | 2 통과 |
| `cargo test ... --lib -- missing_draft_tests explorer_search_tests --test-threads=2 --skip <휴지통 검사 3개>` | 14 통과 |
| `cargo check --quiet --all-targets --manifest-path native/taide-native-app/Cargo.toml ...` | 통과. 경고는 변경하지 않은 파일의 기존 경고뿐(`editor-code-actions.rs` `is_applying`, `zen.rs` `mut`, `application-inlay-hints-tests.rs` `fixture_with_emmet_peek`, 의존성·vendor) |
| `cargo fmt --manifest-path native/taide-native-app/Cargo.toml -- --check` | 처음 1곳 위반(`status-editor.rs` 새 검사의 `read_response` 체인) → 수정 뒤 통과 |

모든 cargo 명령은 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/followups-2`입니다.

검사별 실제 경로:

- 1번: 누락 원본 초안 버튼은 `AppSurfaces`의 `EditorSurfaces` 구현(`show_document` 위 배너)에서 그려지고, `missing_draft_tests`(실제 `NativeApplication`, `editor.saveDraftAs` 버튼 클릭 포함)가 통과합니다. import 이동만이라 새 검사는 없습니다.
- 2번: 실제 앱은 `application.rs` 2908·2917행의 상태 표시줄 그리기가 `status_editor::show_font` → `paint_icon`을 부릅니다. 새 화면 검사 `status_editor::tests::글꼴_아이콘은_원본_lucide_type과_square_terminal을_size_3_icon_default로_그린다`는 두 stepper를 실제 `show_font`로 그린 출력에서, 아이콘 슬롯 중심의 12px 사각형(픽셀 반올림)을 `lucide_icons::texture(Type|SquareTerminal, 12)` 텍스처 mesh가 `appSidebar.iconDefault` 색으로 덮는지 단언합니다. 변경 전 `paint_icon`은 선·베지어·사각 외곽선 shape만 그려 텍스처 mesh가 없으므로 이 단언은 실패합니다(코드 근거, 변경 전 상태로 되돌려 실행하지는 않았습니다).
- 3번: 새 검사 `application::domains::settings::failure_log_tests::실제_app_탐색기_영역_그리기_실패는_오류_종류만_한_번_기록한다`는 실제 `NativeApplication`을 띄우고 프로젝트 하나를 focus한 뒤 `explorer_search_state.explorer_clipboards`를 고갈 상태로 바꿔, 사이드바 탐색기 `begin_explorer`의 clipboard owner mount가 실패하게 합니다. `finish_explorer`를 지나 `FailureLog`에 `native explorer view failed: Internal` 한 줄만 남고(여러 frame 뒤에도) toast가 늘지 않음을 단언합니다. 경로·본문(`native explorer clipboard owner exhausted`)은 문구에 들어가지 않습니다.
- 4번: 새 검사 `file_log::tests::검사_임시_디렉터리는_검사가_실패해도_남지_않는다`가 guard를 가진 closure 안에서 panic을 일으키고 `catch_unwind` 뒤 디렉터리가 없음을 단언합니다. 기존 두 file-log 검사는 같은 guard를 씁니다.

해당 없음: UI crate·taide-model을 바꾸지 않아 remote-web Wasm check와 UI `snippet_` 검사는 실행하지 않았습니다. 사용자에게 보이는 문구를 새로 넣지 않았습니다(로그 문구만, `string_audit` 통과).

## 5. 남은 범위

- 상태 표시줄 stepper의 -/+ 버튼(원본 `font-size-stepper.tsx`의 lucide `Minus`·`Plus`, `size-3`)은 아직 `status-editor.rs` `button`의 자체 path입니다. 이번 지시 범위(Type·SquareTerminal) 밖이라 그대로 두었고, `Lucide` 레지스트리에는 Minus·Plus 변형이 없습니다.
- 16 문서 commands-ui-98 갱신(2026-11-30, 리뷰 수정)의 "쓰이지 않는 `Lucide` 8종"은 그 뒤 widgets-3(`48b037d5`)가 미리보기 화면에서 ChevronLeft(`preview_pdf_surface.rs` 144, `preview_hwp_surface.rs` 129)·ZoomOut·ZoomIn(`preview_pdf_surface.rs` 174·185)·FileQuestion·FileWarning(`preview_status.rs` 114·116·168)·TableProperties(`preview_spreadsheet_surface.rs` 73)를 쓰게 되었고, 이번 변경으로 `Type`도 쓰입니다. 비테스트 코드에서 `Lucide::<변형>` 참조가 없는 변형은 `Music` 1종이며(6절 확인), 삭제는 메인 판단입니다.
- 3번은 종류만 남기므로 서로 다른 `Internal` 실패는 한 줄로 합쳐집니다(editor-field 8.3절 지적, lane 지시의 "문구에는 종류만"과 같은 선택).

## 6. 수정 (followups-2 lane 리뷰 반영, 2026-12-01)

- 과대 판정 정정: 앞선 5절 둘째 항목, 16 문서 commands-ui-98의 2026-12-01 갱신 줄, 작업자 요약은 "쓰이지 않는 `Lucide` 7종"이라고 적었습니다. 2026-11-30 문구에서 `Type`만 뺀 오래된 수치였습니다. `rg -n "Lucide::(ChevronLeft|FileQuestion|FileWarning|Music|TableProperties|ZoomIn|ZoomOut|Type)\b" native`로 다시 세면 `Music`만 참조가 없고(`lucide-icons.rs`의 선언 38행·목록 88행·SVG 172행뿐), 나머지는 base의 widgets-3 `48b037d5`와 이번 `status-editor.rs`가 씁니다(`ChevronLeft`는 `ui-button-tests.rs` 검사에서도 씁니다). 5절과 16 문서 줄을 "`Music` 1종, 삭제는 메인 판단"으로 고쳤습니다. 기능 행 판정(commands-ui-98 complete 유지)에는 영향이 없습니다.
- 병합 충돌 위험(리뷰 비차단): 1번은 `domains/editor.rs`의 `tab_content` File 분기 안 누락 원본 초안 버튼 블록(5707-5713행)과 파일 위쪽 import(20행)를 고칩니다. boundary-2 lane이 같은 `tab_content`·`show_document` 흐름을 바꾸므로 병합 때 이 블록이 겹치면 1번(import 이동)은 버려도 기능에 영향이 없습니다. 같은 파일의 `dispatch_completion`(2891-2895행)·`reconcile_editor_features`(5501행) 변경은 ai-completion-race 묶음 몫이며 각 한두 줄입니다.
- 이번 수정에서 이 묶음의 코드는 바꾸지 않았습니다. 문서 diff만이라 검사는 위 `rg` 재확인과 `git diff`로 대신합니다.
