# 2026-12-16 가운데 안내 화면 4곳의 글꼴·줄 높이·색이 원본과 다름 (e17-font-and-line, e17-measure-pattern-only)

## 증상과 원본

| 화면 | 원본 | native 수정 전(측정) | 검사 |
| --- | --- | --- | --- |
| 앱 파일(settings.json·프롬프트) 열기 실패 | `app-file-pane.tsx` 143 `text-status-error … items-center justify-center text-sm`(14/20) | 글꼴 13, 줄 높이 없음(`colored_label`, egui Body) | 실제 App `file_loading_layout_tests::실제_app_앱_파일을_열지_못한_탭은_…` |
| git 저장소 아님 | `git-panel-container.tsx` 249 `flex-col items-center justify-center gap-3 p-4 text-center text-sm` | 글꼴 14, 줄 높이 없음(galley 16) | UI lib `git_scm::tests::git_저장소가_아닐_때_안내는_…` |
| 빈 pane 파일 없음 | `pane-node-view.tsx` 273 `items-center justify-center text-sm opacity-40` | 글꼴 14, 줄 높이 없음(16) | workbench `빈_pane의_파일없음_안내는_…` |
| 프로젝트 선택 | `app-shell.tsx` 219 `text-app-sidebar-icon-default m-auto`(body 13px) | 글자색이 egui visuals 기본색(`#40FE0080`, `ui.label`) | workbench `슬롯이_없을_때_프로젝트_선택_안내는_…` |

네 화면 모두 위치(가운데)는 원본과 같았습니다.

## 원인

가운데 배치만 맞춘 뒤 글을 egui 기본(`ui.label`, `colored_label`, `LayoutJob::simple`)으로 그려 원본 클래스의 글꼴(text-sm 14)·줄 높이(20)·색을 옮기지 않았습니다.

## 해결

- 앱 파일 열기 실패: `domains/settings.rs` `show_app_file_tab`이 편집기 열기 실패와 같은 `file_loading::show_failed`(14/20, 가운데)를 씁니다. 색은 그대로 `banner_appearance.error`.
- git 저장소 아님: `UI/git-scm.rs` `not_a_repository`가 공용 `centered_stack::galley`로 14px·20px 줄(`NOTICE_LINE_HEIGHT`)의 글을 만듭니다. 위치 계산은 그대로.
- 파일 없음: `UI/shell.rs` 빈 pane 글에 `line_height(EMPTY_EDITOR_LINE_HEIGHT = 20)`.
- 프로젝트 선택: `UI/shell.rs` 글을 `colors.muted`(= `appSidebar.iconDefault`, `presentation.rs` 152)로.

## 검사

네 검사 모두 수정 전 실패(위 표의 측정값), 수정 뒤 통과. 실패·통과 출력은 QA `2026-12-16-native-lane-fix-desktop-17-centered-states.md` 4절.
