# 2026-12-14 텍스트 형식 파일의 기본 열기를 코드 편집기로

## 1. 배경

사용자가 2026-12-14에 병합된 native 개발 빌드를 직접 써 보다가 html 파일을 누르면 코드가 아니라 렌더링된 화면이 열리는 것을 지적했습니다. 원본 TS 앱은 `src/shared/lib/preview-kind.ts`의 확장자 표에 있는 파일(이미지, 동영상, 음성, pdf, html, 시트, 발표, hwp)을 미리보기로 열고, 탐색기 우클릭의 "다른 프로그램으로 열기… → 에디터 / 미리보기"(`file-tree-context-menu.tsx` 117~122행)와 탭 우클릭의 다시 열기로 편집기로 바꿉니다. native도 그대로 옮겨져 있었습니다(기능표 preview-2).

## 2. 사용자 문장과 답

> "그리고 html파일 클릭하니 code view가아니라 바로 rendering되어서 웹페이지가 보이더라 이런것도 파일 열기전에 파일우클릭해서 codeview냐 redering view나 하는것도 좀 해놔야지 (기본으로는 codeivew가되어야지 IDE인데)"

| 질문 | 답 |
| --- | --- |
| "파일을 클릭했을 때 기본을 코드 보기로 바꿀 종류를 골라 주세요. 지금은 원본 앱과 같게 html·svg·csv도 미리보기로 열립니다. 우클릭 메뉴의 \"다른 프로그램으로 열기… → 에디터 / 미리보기\"와 탭 우클릭의 다시 열기는 이미 있고, 기본만 바꾸면 미리보기는 그 메뉴로 엽니다." | "텍스트 형식 모두 (Recommended)": html·htm·svg·csv는 코드 보기가 기본. 텍스트로 볼 수 없는 png·jpg 등 이미지, pdf, xlsx·xls, pptx, hwp, 동영상·음성은 지금처럼 미리보기가 기본 |

## 3. 결정

- html, htm, svg, csv는 일반 열기(탐색기 클릭, 빠른 열기, 검색 결과 등)에서 코드 편집기로 엽니다. 이것은 원본과 다른 동작이고 사용자 결정입니다.
- png·jpg·jpeg·gif·webp·bmp·avif, 동영상, 음성, pdf, xlsx·xls, pptx, hwp·hwpx는 지금처럼 미리보기가 기본입니다.
- 우클릭 메뉴는 그대로 두고 양쪽으로 동작하게 합니다. 원본의 열기 방식 기억(`src/entities/editor/open-with-registry.ts`)은 "에디터" 한 방향뿐이었으므로, 기본이 편집기인 종류에서 "미리보기"를 고른 것도 같은 수명 규칙(탭이 닫히거나 프로젝트가 닫히면 지움, 상한 200개)으로 기억합니다.
- 메뉴 문구는 원본 카탈로그 키(`explorer.openWith`, `explorer.openWithEditor`, `explorer.openWithPreview`)를 그대로 씁니다. 카탈로그는 Tauri 앱과 함께 쓰므로 문구를 바꾸지 않습니다.

## 4. 적용

lane `fix-desktop-7`(지시문 `docs/utils/2026-12-13-native-fix-lanes/fix-desktop-7.json`)이 구현합니다. 기본 열기를 단언하던 기존 검사의 기대값은 이 결정에 맞게 바꾸고 QA에 표로 적습니다.

## 5. 기각된 대안

- html·htm만 바꿈, html·htm·svg만 바꿈: 사용자가 고르지 않았습니다.
- 기본 열기 방식을 설정 항목으로 만듦: 요청에 없는 새 기능이라 하지 않습니다.
