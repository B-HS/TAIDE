# 2026-12-22 탭 제목이 13px이고 탭 줄의 더하기 버튼이 원본보다 4px 왼쪽에 있음

## 증상

| 곳 | 원본 | 고치기 전 |
| --- | --- | --- |
| 탭 제목 글자(탭 줄, 끌기 미리보기) | 12px | 13px |
| 더하기 버튼의 오른쪽 여백 | 4px | 8px |
| 더하기 버튼의 세로 가운데(탭 줄 위끝 기준) | 17.5px | 18px |
| 탭이 잘리는 자리(탭 줄 오른쪽 끝 기준) | 32px 앞 | 40px 앞 |
| 더하기 그림 | 14px lucide `Plus`(칠해진 십자 약 9.3px) | 14px 상자를 끝까지 채운 1px 선 두 개 |

탭 제목이 커서 같은 제목의 탭이 원본보다 넓었고, 더하기 십자는 원본보다 1.5배쯤 컸습니다.

## 원인

- 탭 제목은 글꼴 크기를 정하지 않아 egui `TextStyle::Button`의 기본값 13px로 그려졌습니다. 원본 `tab-item.tsx` 51은 `text-xs`입니다.
- 더하기 버튼의 여백으로 셸 공용 `PADDING`(8)을 썼습니다. 원본 `pane-tab-bar.tsx` 281은 `px-1`입니다. 같은 요소에 `h-9 border-b`가 있어 버튼은 테두리를 뺀 35px의 가운데에 놓입니다.
- 더하기 그림은 아이콘 자산이 없던 때에 선으로 직접 그린 코드가 남아 있었습니다.

## 해결

`UI/shell.rs`에 `TAB_FONT_SIZE`(12)와 `ADD_MENU_PADDING_X`(4)를 두어 탭 제목, 끌기 미리보기의 제목, 더하기 버튼과 탭 목록의 폭에 썼습니다. 더하기 그림은 `UI/lucide-icons.rs`에 `Plus`를 더해 기존 `resources/icons/plus.svg`를 그립니다.

## 검사

UI `탭은_상태마다_…`, `끄는_탭의_미리보기도_…`, `탭바_더하기_버튼은_원본_px_1_items_center처럼_…`(`tests/workbench/shell-tabs-rail.rs`), 실제 App `실제_app_탭과_rail은_…`. 기록은 QA `2026-12-22-native-lane-fix-desktop-20-shell-tabs-rail.md` 4절에 있습니다.
