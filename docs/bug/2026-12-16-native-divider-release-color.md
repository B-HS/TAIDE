# 2026-12-16 분할선을 끌었다 놓은 뒤 색이 기본 색으로 돌아오지 않음 (user-17)

## 증상

사용자 보고(2026-12-16 저녁): "divider 드래그했다가 놓으면 색이 원래대로 안돌아왔다가 다시 드래그해야 원래대로 돌아가". fix-desktop-14 의 분할선 hover 색(`app.focusBorder`)이 들어간 빌드에서 분할선을 끌었다 놓으면 선이 ring 색으로 남았습니다. 어느 분할선인지는 문장에 없습니다.

## 재현(실제 App, headless, 결정적)

`native/taide-native-app/src/application-shell-dividers-tests.rs` 의 임시 탐침(지운 뒤 아래 검사로 바꿈)으로 프로젝트 둘을 좌우로 둔 실제 App 에서 slot 분할선과 탐색기 분리선을 누름 → 끌기 → 놓기로 움직이고 놓은 뒤 프레임마다 선 색을 읽었습니다(고치기 전 코드).

| 경우 | 고치기 전 관찰 |
| --- | --- |
| (가) 분할선 가운데를 눌러 40px 끌고 놓음, 포인터는 선 위 | 놓은 프레임과 이어지는 프레임 모두 ring(`#89_B4_FA`) |
| (가) 이어서 포인터를 선에서 4px 옮김 | ring 유지. 5px 부터 `app.border`(`#31_32_44`) |
| (나) 오른쪽 끝까지 끌어 크기 한계에 닿은 뒤 놓음(포인터가 선에서 약 120px) | 놓은 프레임부터 `app.border` |
| (다) 놓은 뒤 입력 없음 | 놓은 프레임과 다음 프레임에 repaint 요청(`repaint_delay` 0), 그 뒤 요청 없음. 마지막으로 그린 프레임과 그 다음 강제 프레임의 색이 같음(멈춘 화면 없음) |
| (라) 놓은 뒤 포인터를 100px 밖으로 | `app.border` |
| 탐색기 분리선 같은 순서 | 같은 결과(포인터가 분리선 1px 위면 ring, 끌기 뒤 놓아도 포인터가 4px 안이면 ring) |

곧 "끌기 상태가 남음"(후보 1)과 "repaint 가 없어 마지막 프레임이 남음"(후보 2)은 합성 입력으로는 재현되지 않았습니다. 재현된 것은 놓은 뒤 포인터가 선에서 4px 안에 있는 동안 ring 이 남는 것입니다. 분할선을 끌면 선이 포인터를 따라오므로 놓는 순간 포인터는 거의 언제나 그 4px 안에 있습니다.

## 원인

fix-desktop-14(dividers QA 7절 첫 항목)가 hover 색을 8px 누름 영역 전체에 칠하도록 정했습니다. 원본 `PaneSeparator`(`src/features/split/pane-separator.tsx` 18)는 `hover:bg-ring` 이라 색이 분할선 요소 자신(두께 `resizerThickness`, 기본 1px)의 CSS `:hover` 에서만 바뀌고, react-resizable-panels 의 8px 누름 영역(`resizeTargetMinimumSize`)은 문서 전체 pointer 처리라 커서만 바꿉니다. 끄는 동안은 pointer capture 로 요소가 hover 상태입니다. 그래서 원본은 놓은 뒤 포인터가 1px 선 위에 정확히 있지 않으면 곧바로 기본 색으로 돌아오고, native 는 포인터가 8px 안에 머무는 동안 ring 이 남았습니다. `src/` 전역 css 에는 separator·focus 규칙이 없습니다(`rg "separator|focus-visible|outline" src/shared/styles/global.css` 결과는 메뉴·모달 구분선 색 변수뿐).

후보 3(누름이 준 초점이 색에 반영)은 해당 없음: 색 계산은 초점을 읽지 않고, 이번 묶음에서 누를 때 초점을 주게 한 뒤에도 검사가 초점을 가진 분할선이 포인터가 밖이면 `app.border` 임을 단언합니다.

고치는 중에 하나를 더 찾았습니다. 놓으면 `split_regions` 가 끄는 동안의 크기(`data` temp)를 지워 다음 프레임은 snapshot 크기를 쓰는데, host 응답이 오기 전 프레임에서는 분할선이 옛 자리로 되돌아갔습니다. 응답이 egui 다중 pass(fix-desktop-12 의 기본 스크롤 막대 `request_discard`) 중간에 들어오면 둘째 pass 의 hit test 가 첫 pass 의 옛 자리 기준이라, 포인터가 선 위인데도 한 프레임 `app.border` 로 깜빡였습니다(새 검사의 "on the line frame 1 after the release" 실패로 잡힘). 원본은 패널 그룹이 배치를 직접 들고 있어 놓은 자리에서 되돌아가지 않습니다.

## 해결

- `native/taide-native-ui/src/split.rs` `is_divider_ring(response, line)`: 끄는 중이거나 포인터가 칠한 선 상자 위일 때만 ring. 커서는 그대로 8px 누름 영역 hover·끄는 중.
- 같은 규칙을 원본이 `PaneSeparator` 인 모든 곳에 적용: `shell.rs` `split_regions`(slot·pane), `explorer_resize`(사이드바·보조 창 탐색기), `problems_resize`, `git-scm.rs` `graph_separator`, 앱 `editor-markdown.rs` `regions`.
- `shell.rs` `split_regions`: 놓을 때 놓은 크기를 그때의 snapshot 크기와 함께 `released` 로 남기고, snapshot 크기가 바뀔 때까지 그 크기로 그림(되돌아감·한 프레임 깜빡임 제거).
- diff 가운데 sash 는 native 에 색이 없어(hover·끄는 중 모두 그대로) 놓은 뒤 남는 색도 없습니다. Monaco sash 의 hover 색(`sash.hoverBorder`)이 native 에 없는 것은 별도 차이로 QA 에 적었습니다. 갱신(2026-12-22): hover 색을 넣었습니다(`docs/quality-assurance/2026-12-22-native-lane-fix-desktop-20-overlays.md`).

## 검사

- 실제 App `실제_app_프로젝트_사이_분할선과_탐색기_분리선은_끌었다_놓으면_포인터가_선_위일때만_ring_색이고_누름이_준_초점으로_화살표_조절이_이어진다`, `실제_app_markdown_편집기와_미리보기_사이_분할선은_끌었다_놓으면_…`(`application-shell-dividers-tests.rs`): 경우 셋(선에서 3px 떨어져 눌러 끌고 놓음, 선 위를 눌러 끌고 놓음, 크기 한계 너머에서 놓음)마다 놓은 프레임과 repaint 요청이 끝날 때까지의 모든 프레임에서 "포인터가 선 상자 위면 ring, 아니면 border", 마지막 그린 프레임과 다음 프레임의 색이 같음, 누름이 준 초점으로 ArrowLeft 가 크기를 줄임, 포인터를 밖으로 옮기면 border.
- UI `divider_findings`(slot·pane 좌우·상하): 3px 옆 hover 는 border(원본), 선 위 hover 는 ring, 한계 너머에서 놓은 프레임과 다음 프레임 border, 누름 뒤 초점.

## 남은 위험

- 사용자의 "다시 드래그해야 원래대로"는 합성 입력으로 재현하지 못했습니다. OS 가 놓기를 egui 에 전달하지 않는 경우(창 밖 놓기 직전 `CursorLeft` 로 egui-winit 이 버튼 놓기를 버림, `egui-winit-0.36.2/src/lib.rs` 799-842)에는 egui 가 끄는 중으로 남아 ring 이 다음 누름까지 남을 수 있습니다. macOS winit 은 끄는 동안 창 밖 위치도 `CursorMoved` 로 보내므로(`winit-0.30.13/src/platform_impl/macos/view.rs` 1061-1086) 드문 경우로 보고, 실기 항목으로 남겼습니다.
