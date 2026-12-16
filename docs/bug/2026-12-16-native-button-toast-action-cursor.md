# toast 동작 버튼 위에서 커서가 손가락이 아님

> 작성일: 2026-12-16 · lane `fix-desktop-17` button-sweep 묶음(b17-toast-action-cursor) · QA `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-button-sweep.md`

## 증상

동작이 있는 toast(예: 풀 원격, 재시도)의 동작 버튼 위에 포인터를 올리면 native는 화살표 커서를 보였습니다. 원본 sonner는 손가락(`cursor:pointer`)입니다.

## 재현

UI `toast::tests::toast_닫기와_액션_버튼은_원본_sonner처럼_내용이_상자_가운데이고_액션_위에서도_cursor_pointer다`(수정 전): `description false: action [[913.9 735.0] - [959.0 759.0]] hover shows Default, expected the [data-button] cursor:pointer`, 설명 있는 경우도 같음. 같은 검사의 버튼 훑기(닫기·동작 내용 가운데)와 카드 본문 화살표 단언은 수정 전에도 통과.

## 원인

`UI/toast.rs` `show`의 동작 버튼은 `ui.interact`로 직접 그린 누름 대상이라 egui 기본 커서(화살표)를 썼고, 닫기 버튼(fix-desktop-12에서 원 안 손가락으로 고침)과 달리 hover 커서를 정하지 않았습니다. 원본 `node_modules/sonner/dist/index.mjs`의 주입 CSS `[data-sonner-toast][data-styled=true] [data-button]{…cursor:pointer…}`(규칙 내용은 `grep -o`로 확인).

## 해결

동작 버튼 응답이 hover일 때 `PointingHand`를 요청합니다(닫기 버튼과 같은 방식). 카드 본문은 원본에 cursor 규칙이 없어 화살표 그대로입니다.
