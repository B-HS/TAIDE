# 2026-12-22 이름이 긴 플러그인 행에서 판 번호와 상태가 사라지고 빈 안내 상자가 1px 낮음

## 증상

- 플러그인 이름이 행보다 길면 이름이 남은 폭을 모두 차지해 판 번호와 "사용함"·"사용 안 함" 상태가 행 밖으로 밀려 보이지 않았습니다.
- 플러그인이 없을 때 나오는 점선 상자의 높이가 69px(원본 70px)였고, 점선이 상자 경계에 걸쳐 아래 버튼보다 왼쪽으로 0.5px 나왔습니다. 상자의 모서리도 각져 있었습니다(원본 `rounded-md`).

## 원인

- 원본 `plugin-list-body.tsx` 43-54는 이름만 `min-w-0 truncate`이고 판 번호와 상태는 `shrink-0`입니다. native는 왼쪽부터 차례로 그리면서 이름에 `truncate()`만 주어, 뒤에 올 글의 폭을 남기지 않았습니다.
- 안내 상자(`plugin-list-body.tsx` 33 `rounded-md border border-dashed px-3 py-4 gap-1`)는 틀에 테두리 1px을 넣지 않고 틀의 경계선 위에 점선을 그렸습니다.

## 해결

`UI/settings-sections-view.rs`의 `plugin_list`가 판 번호와 상태의 폭을 먼저 재고 남은 폭에만 이름을 줄여 그립니다. 안내 상자는 테두리 1px을 틀 크기에 넣고, 점선을 그 1px의 가운데를 따라 반지름 6px 모서리로 그립니다.

## 검사

UI `플러그인_목록_행은_원본_flex_items_center_gap_2처럼_…`, `플러그인이_없는_안내_상자는_…`. 기록은 QA `2026-12-22-native-lane-fix-desktop-20-dialogs-previews.md` 4절에 있습니다.
