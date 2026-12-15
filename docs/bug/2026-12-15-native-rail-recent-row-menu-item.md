# rail `+` 메뉴의 최근 프로젝트 행이 원본 메뉴 항목과 글꼴·여백·hover가 다르다

- 날짜: 2026-12-15
- 분류: 화면 차이
- 수정 기록: `docs/quality-assurance/2026-12-15-native-lane-fix-desktop-10-visual.md` 2.3절(v10-rail-recent-font)
- 앞 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-6-welcome.md` 6·8절(경로 글자 egui Small 9px)

## 증상

프로젝트 rail의 `+` 메뉴에서 최근 프로젝트 행의 경로가 9px로 작고, 이름은 13px, 행에 안쪽 여백이 없어 위의 "경로로 열기"·"Finder로 열기" 항목보다 왼쪽에서 시작하며, 마우스를 올려도 항목 배경이 바뀌지 않았습니다.

## 원본

`src/features/project/sidebar-add-project-menu.tsx` 60-78과 `src/shared/ui/dropdown-menu.tsx` 55-57:

- 항목: `DropdownMenuItem`(`relative flex cursor-default items-center gap-2 rounded-sm px-2 py-1.5 text-sm … focus:bg-menu-item-hover data-[disabled]:pointer-events-none data-[disabled]:opacity-50`) + `max-w-72 flex-col items-start gap-0`.
- 이름: `w-full truncate`, `text-sm`(14px, 줄 20), 메뉴 내용 `text-app-foreground`.
- 경로 줄: `text-app-sidebar-icon-default flex w-full min-w-0 items-center gap-1 text-xs`(12px, 줄 16), root 누락이면 `TriangleAlert size-3`(색 `[&_svg]:text-muted-foreground` = `--taide-app-sidebar-icon-default`, `global.css` 149)와 문구, 경로 `truncate`.
- hover(Radix는 포인터 이동으로 항목에 focus): `bg-menu-item-hover`, `rounded-sm`(`--radius` 6 − 2 = 4). 비활성 항목은 `pointer-events-none`이라 배경이 바뀌지 않습니다.

## 원인

`native/taide-native-ui/src/shell.rs` `welcome_recent_row`의 `RecentRowPlace::RailMenu` 갈래가 여백 0, 이름 `TextStyle::Body`(13px, 줄 높이 없음), 경로 `TextStyle::Small`(egui 기본 9px; 앱은 `Body`만 13으로 바꿈, `presentation.rs` `apply_text_styles`)이었고, hover 배경은 Welcome 갈래에만 있었습니다.

## 해결

RailMenu 갈래가 `ui_menu`의 항목 상수(`ITEM_PADDING` 8·6, `FONT_SIZE` 14, `LINE_HEIGHT` 20)와 경로 12/16(Welcome과 같은 `WELCOME_TEXT_XS_*`)을 쓰고, 활성 행이 hover·focus일 때 `Tokens::menu_item_hover`를 `RADIUS_SM`(4)로 깝니다. 색(이름 `app.foreground`, 경로 `appSidebar.iconDefault`)과 말줄임(이름·경로 한 줄 truncate, 최대 폭 288)은 원래 원본과 같아 그대로입니다.

## 재현

UI `tests/workbench.rs` `rail_추가메뉴의_최근_행은_원본_dropdown_menu_item처럼_px_2_py_1_5에_text_sm_이름과_text_xs_경로를_한줄로_말줄임하고_hover에만_menu_item_hover를_깐다`: 고치기 전 `(13.0, 15.0, …, 9.0, 10.0, …)`, `name [[57.0 229.0] …]`(행 왼쪽·위와 같은 자리), hover 배경 없음으로 실패, 고친 뒤 통과.
