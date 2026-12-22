# 2026-12-22 Git 그래프 분리선에 초점과 키보드 크기 조절이 없음

## 증상

Git 패널의 변경 목록과 그래프 사이 분리선을 눌러도 초점이 가지 않고, 화살표·Home·End로 크기를 바꿀 수 없었습니다. 분리선을 움직이지 않고 눌렀다 놓기만 해도 같은 높이를 저장했습니다.

## 원인

- `native/taide-native-ui/src/git-scm.rs` `graph_separator`가 끌기만 처리했습니다. 원본(`git-panel.tsx` 649)은 `react-resizable-panels`의 separator라 누르면 초점을 얻고 키로 크기를 바꿉니다(`react-resizable-panels.js` 1114-1199).
- 놓을 때 높이가 달라졌는지 보지 않고 항상 `Intent::ResizeGraph`를 냈습니다. 원본은 배치가 같으면 `onLayoutChanged`를 부르지 않습니다(같은 파일 1613).

## 해결

- 주 버튼으로 누르면 초점을 주고, 초점이 있는 동안 ↑/↓는 5%, Home은 최대, End는 접힘으로 바꿉니다. 최소 높이에서 줄이면 접히고 접힌 상태에서 늘리면 최소 높이로 펼쳐집니다(`keyboard_graph_height`).
- `GraphLayout.settled`(끌기를 뺀 높이)와 다를 때만 기록합니다. 저장 지연 120ms와 "접힘 변화는 접힘만 기록"하는 규칙은 그대로입니다.
- 접근성 노드에 조절 대상, 방향, 비율 값을 넣었습니다.

## 검사

UI `그래프_분리선은_누르면_초점을_얻고_…`, `그래프_분리선은_화살표로_조절하는_동안_…`(`git-scm-sweep-tests.rs`), 실제 App `실제_app_그래프_분리선은_누르기만_하면_…`, `실제_app_그래프_분리선은_끌었다_놓으면_…`(`application-git-panels-tests.rs`). 네 검사 모두 고치기 전에 실패했습니다. QA `2026-12-22-native-lane-fix-desktop-20-git-panels.md`.
