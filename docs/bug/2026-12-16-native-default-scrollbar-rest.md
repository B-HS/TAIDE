# 2026-12-16 원본 기본 막대가 나오는 남은 다섯 곳이 egui 떠 있는 막대를 그림 (s17-default-scrollbar-rest)

## 증상

원본에서 `global.css` 325-345 기본 막대(폭 10, 내용 자리 차지, 둥근 `scrollbar.thumb`, hover `scrollbar.thumbHover`, `scrollbar.track` track)가 나오는 곳 가운데 다섯 곳이 native 에서 egui 기본(떠 있는 얇은 막대, 전경색 thumb, 자리 차지 없음)으로 그려졌습니다.

- 마크다운 미리보기 코드 블록(`markdown-preview.tsx` 18 `[&_pre]:overflow-x-auto p-3`): 막대가 `pre` 의 padding 안쪽(좌우 12 들어간 폭)에 떠 있었고 `pre` 높이가 늘지 않았습니다.
- 스프레드시트 시트 탭 줄(`spreadsheet-preview.tsx` 55 `overflow-x-auto px-2 py-1 border-b`): 같은 방식이었고, 줄 높이가 원본 33 이 아니라 32 였습니다(border 가 아래 padding 의 마지막 1px 위에 겹침).
- breadcrumbs(`breadcrumbs-bar.tsx` 183 `h-8 overflow-x-auto border-b px-2`): 막대가 px-2 안쪽 폭에 떠 있었고, 항목 가운데가 border 를 뺀 31 이 아니라 32 기준(0.5 아래)이었으며, border 선이 32 상자 아래로 0.5 넘쳐 그려졌습니다(`hline(rect.bottom())`).
- 커밋 메시지 textarea(`commit-box.tsx` 59)와 스니펫 본문 textarea(`snippet-entry-editor.tsx` 56): 막대가 padding 안쪽 내용 상자에 떠 있었습니다. 커밋 textarea 는 egui `min_scrolled_height` 기본 64 때문에 스크롤 영역이 내용 상자(48)보다 16 커서 넘친 줄이 상자 아래로 그려질 수 있었습니다.

## 원인

앞 lane(fix-desktop-12 scrollbar)이 공용 `ui_scroll::show_default` 를 만들고 여섯 곳에 적용했지만, 이 다섯 곳은 그 묶음의 고치는 파일 밖이라 남겨 두었습니다(그 QA 7절). 다섯 곳 모두 원본 padding 이 스크롤 내용 안쪽 여백인데 native 는 padding 을 스크롤 영역 바깥 `Frame.inner_margin`(또는 내용 상자 계산)으로 두어, 막대를 그대로 바꾸기만 하면 원본 자리(padding 상자 끝)가 되지 않는 구조였습니다.

## 해결

다섯 곳 모두 `show_default` 를 쓰고, padding 을 egui `ScrollArea::content_margin` 으로 옮겨 스크롤 영역이 원본 padding 상자와 같아지게 했습니다.

- breadcrumbs: 스크롤 영역 = border 를 뺀 31 높이, 내용 높이 = 막대를 뺀 남은 높이(넘치면 21), border 선 = `rect.bottom() − 0.5`(32 상자의 마지막 1px 줄).
- 시트 탭 줄: Frame 아래 여백 1 을 두어 border 가 막대 아래 자기 줄에 그려짐(줄 높이 33, 넘치면 43).
- 커밋 textarea: 스크롤 높이를 padding 상자 높이로 고정(`min_scrolled_height`).

## 검사

수정 전 실패 → 수정 뒤 통과(QA `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-scrollbars.md` 4절): UI `미리보기_코드_블록이_가로로_넘치면_…`, `커밋_메시지_textarea가_세로로_넘치면_…`, `스니펫_본문_textarea가_세로로_넘치면_…`, 앱 `breadcrumb_경로가_가로로_넘치면_…`, 실제 App `실제_app_breadcrumb_경로가_넘치면_…`, `실제_app_spreadsheet_시트_탭_줄이_넘치면_…`.

## 남긴 것

egui 한계로 남는 차이(track 모서리 반지름, track 누름 동작, thumb 최소 길이)는 fix-desktop-12 scrollbar QA 6절 그대로입니다. 시트 데이터 위 잘림 안내 줄(`spreadsheet-preview.tsx` 75 `border-b px-3 py-1`)도 border 를 아래 padding 위에 겹쳐 그려 원본보다 1 낮지만 막대가 없는 줄이라 이번에 바꾸지 않았습니다(QA 6절).
