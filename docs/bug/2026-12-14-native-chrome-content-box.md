# slot 헤더·상태바: 내용 칸이 경계선 1px을 빼지 않고, 상태바 내용은 칸 위에 붙음

> 작성일: 2026-12-14 · lane `fix-desktop-3` visual 묶음(vis-slot-close, vis-statusbar) · QA `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-3-visual.md`

## 대상 파일

- `native/taide-native-ui/src/shell.rs` `main_window`의 상태바 영역, slot 헤더(`slot` 그리기)
- 검사 `native/taide-native-ui/tests/workbench.rs`, `native/taide-native-app/src/application-project-rail-tests.rs`

## 증상

- slot 헤더(창에 slot이 2개 이상일 때): 닫기 버튼·이름·root 누락 경고가 원본보다 0.5px 아래. Retina(배율 2)에서 기기 1px 아래로 보입니다. 원본 `shell-slot-header.tsx` 36 `flex h-6 items-center border-b`는 하단선을 뺀 23px 칸의 가운데(위끝 + 11.5)에 둡니다.
- 상태바: 내용(Problems, LSP, IDE, 키 조합, 글꼴 크기, 사용량, 커서)이 위끝 + 9에 가운데를 두어 원본(`status-bar.tsx` 97 `flex h-6 items-center border-t`, 상단선 아래 23px 칸의 가운데 = 위끝 + 12.5)보다 3.5px 위에 붙어 있었습니다. 이전 검토(fix-desktop-2 QA 7절)는 0.5px로 추정했으나 측정값은 3.5px였습니다.

## 원인

- 두 곳 모두 내용 칸을 `rect.shrink2(vec2(PADDING, 0.0))`로 잡아 경계선 1px(border-box의 `border-b`/`border-t`)을 내용 칸에 포함했습니다.
- 상태바는 거기에 더해, 셸의 `child`가 `top_down(Align::Min)`이고 앱의 `status_bar`가 `ui.horizontal`을 쓰는데 egui `horizontal`은 높이 `interact_size.y`(18)인 줄을 부모 칸 위끝에 잡습니다(벤더 `ui.rs` 2375-2393). 그래서 내용이 24px 칸의 가운데가 아니라 위 18px의 가운데에 놓였습니다.
- 언제부터: `40057316`(첫 체크포인트)부터의 배치입니다.

## 해결

- slot 헤더: 내용 칸 = `(left + 8, top) ~ (right − 8, bottom − 1)`.
- 상태바: 내용 칸 = `(left + 8, top + 1) ~ (right − 8, bottom)`, 그 안을 `with_layout(Layout::left_to_right(Align::Center))`로 감싸 `surfaces.status_bar`를 부릅니다. 앱 `status_bar`는 바꾸지 않았습니다(가운데 정렬 부모 안의 `horizontal` 줄은 세로 가운데에 놓임).
- 픽셀 맞춤: 배율 2에서는 반올림이 없어(3.5px = 기기 7px) 원본과 같고, 배율 1에서는 원본 WebKit과 egui `round_rects_to_pixels` 모두 .5를 올려 같은 위치입니다.

## 검사

- UI `슬롯_헤더_내용은_원본_h_6_border_b_items_center처럼_하단선_위_23px의_가운데에_놓인다`: 수정 전 닫기 33~49·이름 34~48(헤더 위끝 29, 기대 가운데 40.5)로 실패 → 통과.
- UI `상태바_내용은_원본_h_6_border_t_items_center처럼_상단선_아래_23px의_가운데에_놓인다`: 수정 전 글자 776~791(기대 가운데 788.5)로 실패 → 통과.
- 실제 App `실제_app_상태바_내용은_원본_h_6_border_t_items_center처럼_상단선_아래_23px의_가운데에_놓인다`: 수정 전 Problems 버튼 676.8~693.2, 글자 5개 가운데 685(기대 688.5)로 실패 → 통과.
