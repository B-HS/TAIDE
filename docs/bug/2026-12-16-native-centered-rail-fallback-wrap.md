# 2026-12-16 좁은 rail 오류 경계 fallback 글이 단어 가운데에서 줄이 바뀜 (e17-rail-fallback-overflow)

## 증상

56px Activity Bar(rail)가 panic 으로 fallback 을 그리면 설명 글 "Something went wrong."이 `"Somethin" / "g went " / "wrong."`처럼 단어 가운데에서 끊겼습니다(UI lib 검사, egui 기본 글꼴 12px 에서 "Something" 폭 약 57px).

원본 `src/shared/ui/error-boundary.tsx` 68 은 `flex flex-col items-center justify-center gap-2 p-4 text-center`입니다. CSS 는 단어 사이(공백, CJK 글자 사이)에서만 줄을 바꾸고, `items-center` 자식 `span`의 폭은 `p-4` 안쪽 폭(56 − 32 = 24)과 가장 넓은 단어 폭 중 큰 값입니다. 그래서 원본은 "Activity" / "Bar", "Something" / "went" / "wrong."처럼 단어 단위로 줄을 바꾸고, rail 보다 넓은 한 단어는 가운데를 기준으로 양쪽으로 넘칩니다.

## 원인

native fallback 은 label·설명을 영역 폭(56)에서 감쌌습니다(`error-boundary.rs` `wrap_width = rect.width()`, 2026-10-27 결정 "영역 폭 전체를 줄바꿈 폭"). egui 는 줄 안에 단어 경계 후보가 없으면 아무 글자에서나 끊습니다(epaint 0.36.2 `text_layout.rs` 1314-1323 `RowBreakCandidates::get`의 `.or(self.any)`). 그래서 줄 폭보다 넓은 단어가 단어 가운데에서 끊겼습니다.

앞 lane QA(`2026-12-15-native-lane-fix-desktop-13-empty-states.md` 2절 9번, 6절)가 적은 "글이 rail보다 넓어 넘침, x +4"는 측정 기준이 바뀐 지금(fix-desktop-18, 보이는 부분만 잼) 재현되지 않았습니다. 지금 코드에서 rail 의 key 문자열 검사가 넘친 것은 label·설명이 아니라 재시도 버튼(`common.retry` key, 94px)과 그 글이었고, 원본 `Button`도 `whitespace-nowrap`(`button.tsx` 8)이라 같은 경우 가운데를 기준으로 넘칩니다.

## 해결

`error-boundary.rs` `line_box`: 열 영역 fallback 의 label·설명 줄 폭 = max(영역 폭 − 2 × 16(`p-4`), 공백으로 나눈 단어 중 egui 가 안에서 끊지 않는 단어의 최대 폭). CJK 한자·가나가 든 단어는 egui 가 글자 사이에서 끊으므로(`font.rs` 863-879 `is_cjk`와 같은 범위 `CJK_BREAKABLE`) 최대 폭 계산에서 뺍니다. 줄 영역(상태 표시줄)은 그대로 줄바꿈 없음입니다. stack 상자(fix-desktop-18)는 바꾸지 않았습니다.

결과: 단어는 끊기지 않고, `p-4` 안쪽 폭보다 넓은 줄은 원본처럼 단어 사이에서 감기며, rail 보다 넓은 한 단어만 가운데 기준으로 넘쳐 영역 clip 에 잘립니다(원본은 넘친 부분이 이웃 위로 보임, 2026-10-27 결정의 clip 유지).

## 검사

- UI lib `error_boundary::tests::좁은_rail의_fallback_글은_원본_p_4_text_center처럼_단어_사이에서만_줄을_바꾸고_rail_안_가운데에_놓인다`(실제 en 카탈로그 문구): 수정 전 `"Something went wrong." breaks inside a word: ["Somethin", "g went ", "wrong."]`, 수정 뒤 통과.
- workbench `assert_fallback`: rail 예외를 지우고 모든 열 영역에서 label·설명 galley 와 재시도 버튼의 가로 가운데, 여러 단어 줄의 영역 안 배치를 단언합니다(넘침은 한 단어 줄만 허용, 원본 근거 위). workbench 100 → 102 통과(새 shell 검사 2개 포함).

## 리뷰 반영(2026-12-16): 한글 단어가 줄 폭을 넓혀 rail 밖으로 나감

### 증상

로케일 ko 에서 rail fallback 의 설명 "문제가 발생했습니다."가 67px 폭 galley(`[[-6.0 284.0] - [61.0 332.0]]`, 줄 `"문제가 " / "발생했습니다" / "."`)로 56px rail 왼쪽 6px·오른쪽 5px 넘쳐 fallback 의 `set_clip_rect(rect)`에 잘렸습니다. label "액티비티 바"도 51px 한 줄 `"액티비티" / " 바"`였습니다(Noto Sans KR 글꼴로 잰 UI lib 검사). 위 해결 전에는 영역 폭 56 에서 감겨 모두 보였으므로 위 해결이 만든 퇴행입니다.

### 원인

`line_box`가 줄바꿈 가능 단어에서 한자·가나만 빼고 한글을 빼지 않아, "발생했습니다."를 끊기지 않는 단어로 재어 줄 폭을 그 폭까지 넓혔습니다. 원본 WebKit 은 `word-break: normal`에서 한글 음절 사이에서도 줄을 바꾸므로(UAX #14 H2·H3) `span` 폭은 `p-4` 안쪽 24 입니다. egui 도 줄보다 넓은 한글 단어는 `any` 후보로 음절 사이에서 끊습니다(epaint 0.36.2 `text_layout.rs` 1314-1323). 처음 QA 6절에 적은 "egui 는 한글을 공백에서만 끊는다"는 틀린 전제였습니다.

### 해결

`CJK_BREAKABLE`에 한글 음절(U+AC00–D7A3)과 자모(U+1100–11FF, U+3130–318F, U+A960–A97F, U+D7B0–D7FF)를 더했습니다. 한글이 든 단어는 줄 폭을 넓히지 않고, egui 가 24 줄 폭에서 음절 사이로 감쌉니다.

### 검사

- UI lib `error_boundary::tests::좁은_rail의_ko_fallback_글은_원본처럼_한글_음절_사이에서_p_4_줄_상자로_줄을_바꿔_rail_안_가운데에_놓인다`: 앱 검사 글꼴 fixture `NotoSansKR-Variable.ttf`와 실제 ko 카탈로그 문구로 그립니다. 수정 전 실패(위 증상의 두 galley 값), 수정 뒤 통과.
- UI lib `…::좁은_rail의_ja_fallback_글은_한자_가나_사이에서_줄을_바꿔_rail_안_가운데에_놓인다`: `NotoSansJP-Variable.ttf`와 ja 문구. 수정 전후 모두 통과(한자·가나는 처음부터 빠져 있었음, 덮개 확인용).
