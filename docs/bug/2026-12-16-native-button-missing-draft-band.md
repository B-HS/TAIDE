# 원본이 지워진 초안 화면의 경고 띠가 원본과 다름(띠 배경·아이콘 없음, 버튼이 글 옆에 붙음)

> 작성일: 2026-12-16 · lane `fix-desktop-17` button-sweep 묶음(b17-missing-draft-band) · QA `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-17-button-sweep.md`

## 증상

dirty 초안이 있는 파일을 디스크에서 지운 뒤 그 탭을 열면, native는 오류색 글("원본 파일이 삭제됨")과 Save Draft As 버튼을 한 줄에 붙여 그리고(띠 배경·경고 아이콘 없음, 글 13px), 그 아래 초안을 egui 기본 monospace(줄 15px, 여백 없음)로 그렸습니다. 원본은 오류색 15% 띠 안에 14px 경고 아이콘·12px 글을 왼쪽에, 버튼을 띠 오른쪽 끝에 두고, 초안을 `px-3 py-2` 안 `font-mono text-xs`로 그립니다.

## 재현

실제 App `missing_draft_scrollbar_tests::실제_원본이_지워진_초안_보기는_원본_editor_pane처럼_오류색_15퍼센트_띠_…`(수정 전): `no bg-status-error/15 band; texts Some(([[297.0 66.5] - [659.4 81.5]], TextFormat { font_id: FontId { size: 13.0, … } …`. 같은 파일의 막대 검사(py-2 기대로 바로잡은 뒤): 막대 위끝이 초안 글 위끝과 같음(원본은 `pre`의 `py-2` 위).

## 원인

`APP/domains/editor.rs`의 누락 초안 분기가 `ui.horizontal`에 `colored_label`과 `ui_button::show`를 차례로 넣고, 초안을 `RichText::monospace()`로 바로 그렸습니다. 원본 `src/widgets/editor-pane/editor-pane.tsx` 383-393의 띠(`bg-status-error/15 text-status-error flex shrink-0 items-center gap-2 px-3 py-1.5 text-xs`, `TriangleAlert size-3.5`, 글 `flex-1`)와 `pre`(`px-3 py-2 font-mono text-xs text-app-foreground`)를 옮기지 않았습니다.

## 해결

`APP/file-loading.rs`에 `show_missing_draft`를 두고 편집기 분기는 그 함수를 부릅니다. 띠는 `statusIndicator.error` × 0.15 채움, 안쪽 여백 12·6, 높이 24(`Size::Xs`) 줄에서 14px `Lucide::TriangleAlert`(오류색) → 8 → 12/16 오류색 글, 버튼은 오른쪽 끝(outline xs, 부모 색 상속). 초안은 `ui_scroll::show_default`(기존 막대) 안 `Margin(12, 8)`에 `FontId::monospace(12)`·줄 16·`app.foreground`·줄바꿈(`whitespace-pre-wrap`)으로 그립니다. 띠 아래 간격은 0(`flex-col`). 좁은 폭에서 글은 버튼과 겹치지 않게 `…`로 줄입니다(원본은 줄바꿈, QA 5절).

## 검사

- 실제 App `실제_원본이_지워진_초안_보기는_…_저장_버튼을_띠_오른쪽_끝_세로_가운데에_둔다`: 띠 높이 36·색, 아이콘 14·왼쪽 12·색, 글 12/16·아이콘 오른쪽 8·색, 버튼 xs·오른쪽 12·세로 가운데, 초안 글꼴·위치·색, `button_audit::findings`.
- 실제 App `실제_원본이_지워진_초안_보기가_넘치면_…`: 막대 위끝 = 초안 글 위끝 − 8(`py-2`), 글 오른쪽 ≤ 막대 왼쪽 − 12(`px-3`).
