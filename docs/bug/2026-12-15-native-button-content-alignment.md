# 버튼 안 아이콘·글자가 상자 위쪽에 붙고(user-8), 폴더 아이콘이 검은색(user-14)

> 작성일: 2026-12-15 · lane `fix-desktop-13` buttons 묶음 · QA `docs/quality-assurance/2026-12-15-native-lane-fix-desktop-13-buttons.md`

## 증상

- user-8: 개발 빌드 Welcome의 Open Folder·Open File·New Terminal 버튼 안 아이콘과 글자가 버튼 세로 가운데가 아니라 위쪽에 붙어 있고, 채워진 Open Folder가 옆 테두리 버튼과 1px 어긋나 보였습니다("이런 자잘한 button align 문제도 좀 잘 해결해두고").
- user-14: 설정 Plugins의 "Open Plugins Folder" 버튼에서 폴더 아이콘만 검은색이었습니다(글자는 밝은 색, "얘는 왜 검은색 아이콘이고").

## 재현

- UI 하네스 `welcome_버튼_세_개는_배율_1과_2와_비활성에서도_원본_button_default처럼_36px_상자_세로_가운데에_16px_아이콘과_글자를_여백_12_간격_8로_그린다`(`tests/workbench.rs`): 수정 전 Open Folder 글자 줄 중심이 상자 중심보다 8px 위(`text line center y 326.5 instead of 334.5`), outline 두 버튼은 7px 위(테두리 1px만큼 덜 올라가 채운 버튼과 1px 어긋남). 배율 1·2, 프로젝트 0개(비활성 Open File·New Terminal)와 Welcome 탭 모두 같음.
- UI `ui_button::tests::show와_고정_id_버튼은_부모_layout과_배율과_무관하게_…`: 수정 전 `show`가 `left_to_right(Min)`에서 모든 크기의 내용을 위로(-8/-4/-6), `top_down(Min)`의 icon-xs 아이콘과 `cross_justify` 전체폭 버튼의 내용을 왼쪽으로 붙임. `show_with_id`는 통과.
- UI `icons::tests::아이콘_raster는_모두_흰색이라_…`: 수정 전 `Trash`·`Plus`·`FolderOpen` raster가 검은 픽셀(배율 1에서 98·36·94개). `lucide_icons::tests::native_resource의_svg는_모두_흰색_raster라_…`: 수정 전 `snippets/folder-open.svg`·`plus.svg`·`trash-2.svg`·`toasts/success.svg`·`problems/palette.svg`가 흰색이 아닌 픽셀을 가짐.

## 원인

- user-8: `ui_button::show`가 내용을 egui `Button`의 `AtomLayout`에 맡기는데, `AtomLayout`은 정렬을 따로 주지 않으면 부모 `Ui` layout의 `horizontal_align`·`vertical_align`으로 내용 묶음을 놓습니다(`native/vendor/egui-input/src/atomics/atom_layout.rs` 341-343, `paint_at` 619). Welcome 버튼 줄은 `left_to_right(Align::Min).with_main_wrap(true)`라 세로 정렬이 위(Min)였고, 36px 상자 안 20px 글자 줄이 맨 위에 그려졌습니다. outline은 테두리 1px이 frame margin이라 7px만 위였습니다. 같은 helper를 쓰는 다른 화면도 부모가 세로 가운데가 아닌 layout이면 같은 결함입니다. 원본 `button.tsx` 8은 `items-center justify-center`라 부모와 무관하게 가운데입니다.
- 고정 폭 글자 버튼(대화상자 footer의 두 열·전체폭)은 글자 atom에 상자 폭 전체를 `atom_size`로 줘서 글자가 그 칸 왼쪽(`item_rect.min`)에 그려졌습니다(`atom_layout.rs` 643·668).
- user-14: 설정 아이콘 레지스트리(`icons.rs`)는 SVG를 흰색 raster로 만들고 버튼이 글자색으로 tint하는 구조인데, `resources/snippets/*.svg` 3개가 `stroke="currentColor"`였습니다. usvg는 `currentColor`를 기본 `color`(검정)로 풀어 raster가 검은색이 되고, tint는 곱셈이라 어떤 글자색을 줘도 검은색으로 그려졌습니다. 같은 파일을 쓰는 스니펫 추가·삭제 아이콘, 설정의 폴더 열기 버튼(설정 파일·테마·스니펫 폴더), 토스트 success 아이콘(`fill="currentColor"`)도 같았습니다.

## 언제부터

- user-8: Welcome 버튼이 `ui_button::show`로 옮겨진 2026-11-30 controls-2 묶음부터(기능표 commands-ui-68). 2026-12-14 fix-desktop-6 welcome 묶음은 열 배치만 단언하고 버튼 안 내용 위치는 단언하지 않았습니다.
- user-14: snippets 아이콘 파일이 처음 들어온 시점부터. 기존 검사는 tint 값만 보고 raster 색을 보지 않았습니다.

## 해결

- `ui-button.rs` `show`: 내용을 `[grow, 아이콘, 간격 strut, 글자, grow]` atom으로 만들고 layout gap을 0으로 둡니다. strut은 폭이 아이콘-글자 간격(크기별 8·6·4, 둘 중 하나만 있으면 0)이고 높이가 상자 내용 높이(크기 높이 − outline 테두리 2)라 내용 묶음이 상자 높이를 채우고, 각 atom은 자기 칸 안 기본 `CENTER_CENTER`로 세로 가운데에 놓입니다. 양끝 grow atom이 남는 폭을 반씩 나눠 가로 가운데(`justify-center`)가 됩니다. 고정 폭 글자 버튼은 `atom_size` 대신 `atom_max_width`로 글자 폭만 제한합니다. 상자 크기·id·접근성 이름은 그대로입니다.
- `resources/snippets/folder-open.svg`·`plus.svg`·`trash-2.svg`의 `stroke`, `toasts/success.svg`·`problems/palette.svg`의 `fill`을 다른 레지스트리 파일과 같은 `white`로 바꿨습니다.
- 훑기 검사에서 드러난 설정 Appearance 테마 고르기 행: 선택 버튼 칸을 원본 내용 상자(테두리 1 + `py-2` 안쪽)로, 이름·종류 두 줄을 원본 `text-xs` 줄 높이 16으로 그립니다(`settings-view.rs`, 수정 전 내용 묶음이 칸 중심보다 2px 위). 같은 `text` 함수를 쓰는 언어 선택 트리거 글자도 16px 줄로 가운데에 놓입니다.

## 검증

- 위 재현 검사 4개 실패 → 통과, 새 훑기 검사(Welcome·두 slot shell·설정 전체 section·알림/대화상자/drawer·표시 대화상자·검색 패널·키 바인딩 편집기) 통과, 실제 App `실제_app_welcome_버튼_세_개는_원본_button_items_center처럼_…`(UI 수정 뒤 작성, 통과). 명령과 수는 QA 6절.

## 남은 위험

- 실제 픽셀은 GUI를 띄우지 않아 확인하지 못했습니다(QA 8절 실기 항목).
- 훑기 검사는 접근성 역할이 Button인 노드와 그 안의 글자·texture 아이콘만 잽니다. 선으로 그린 글리프(닫기 X 일부, 체크)·나중에 그리는 deferred 아이콘(검색 패널·git 패널)은 내용으로 잡히지 않습니다. 앱 crate 표면(터미널 실패 화면, 미리보기 도구 줄, git 패널, 명령 팔레트, 상태바, toast 동작)은 이번 묶음에서 훑지 못했습니다(QA 7절).
- 고정 폭 글자 버튼에서 글자가 상자보다 길면 이전에는 넘쳐 그렸고 이제는 `…`로 줄입니다(원본은 `whitespace-nowrap`으로 넘침). 지역화 문구가 짧아 지금 화면에는 해당이 없습니다.
