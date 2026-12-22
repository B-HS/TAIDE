export const meta = {
  name: "native-editor-parity-audit",
  description:
    "정식 출시 전 편집기 영역 원본 대조: 본문, 표시와 스크롤, 떠 있는 위젯을 캡처와 코드로 비교(읽기 전용)",
  phases: [
    {
      title: "Compare",
      detail: "캡처를 나란히 보고 Monaco 의 값과 native 의 값을 대조",
      model: "opus",
    },
  ],
};

const ROOT = "/Users/hyunseokbyun/development/TAIDE";
const OLD = "/Users/hyunseokbyun/development/TAIDE-lanes/old-taide";
const UI = ROOT + "/native/taide-native-ui/src";
const APP = ROOT + "/native/taide-native-app/src";
const QA = ROOT + "/docs/quality-assurance";
const ACK = ROOT + "/docs/acknowledge";
const PARITY = "/Users/hyunseokbyun/development/TAIDE-lanes/parity";

const BACKGROUND = `
당신은 TAIDE(macOS 데스크톱 IDE)의 화면 대조 검토자입니다. 한국어 존댓말, 이모지 금지.

# 배경
TAIDE 는 Tauri + React/TypeScript 앱(원본, v0.3.0)을 Rust(egui)로 옮긴 native 앱입니다. 곧 정식 출시하고, 사용자는 출시된 앱을 실사용하며 처음으로 화면을 직접 확인합니다. 그 전에 주요 화면이 원본과 눈에 띄게 다른 곳을 찾아 고치려고 합니다.
- native 코드: ${UI}(화면), ${APP}(앱 연결). 원본 코드: ${OLD}/src(React, Tailwind), ${OLD}/src-tauri, 공용 스타일 ${OLD}/src/shared/styles/global.css.
- 원본이 쓴 라이브러리(Monaco, Radix, react-resizable-panels, cmdk, sonner, Tailwind)의 소스와 CSS 는 ${ROOT}/node_modules 에 있습니다.
- 사용자는 작은 어긋남도 직접 짚어 왔습니다(버튼 글자 쏠림, 분할선 색, 메뉴 아이콘 정렬, 커서, 빈 화면의 가운데 정렬). 한 곳이 다르면 같은 종류 전체를 봅니다.

# 절대 규칙
- 읽기 전용입니다. 파일을 만들거나 고치지 않고, git 상태를 바꾸지 않고, cargo·bun·GUI·네트워크를 실행하지 않습니다. 읽기는 Read·Grep·Glob 과 한 줄짜리 rg, ls, sed -n, git log/show 만 씁니다. 다른 에이전트를 띄우지 않습니다.
- 예외로 다음은 허용합니다: python3 ${ROOT}/docs/utils/2026-12-22-native-screen-driver/compare.py 실행(결과 그림은 ${PARITY}/lanes/editor-audit/compare/ 아래), 그 그림과 ${PARITY}/shots/ 아래 PNG·JSON 읽기, 중간 결과를 ${PARITY}/lanes/editor-audit/<영역 키>.json 에 쓰기.
- 앞선 시도는 읽은 양이 너무 많아 답을 내지 못하고 끝났습니다. 파일을 통째로 읽지 않고 rg 로 자리를 찾아 필요한 구간만 읽습니다. Monaco 소스는 options 기본값과 해당 위젯의 CSS·레이아웃 함수만 봅니다. 요소 다섯 개를 볼 때마다 찾은 것을 중간 결과 파일에 적습니다. 자료가 많아지면 남은 요소를 notCovered 에 적고 답합니다.
- .env, secrets/, 키 파일은 읽지 않습니다.
- 코드를 양쪽 다 열어 확인한 것만 차이로 적습니다. 파일과 줄 번호, 계산한 px 값을 함께 적습니다. 추측은 certainty 를 uncertain 으로 두고 무엇을 못 봤는지 적습니다.

# 차이로 적지 않는 것(이미 정한 "원본과 다름")
다음 문서의 결정은 그대로 둡니다. 먼저 훑어 읽습니다: ${ACK}/2026-12-14-native-text-preview-default-editor.md, 2026-12-15-native-menu-icons-removed.md(우클릭 메뉴 아이콘 제거), 2026-12-15-native-slot-header-drag.md, 2026-12-15-native-ai-providers-anthropic-gemini.md, 2026-12-16-native-shortcut-new-commands.md, 2026-12-14-native-remote-removal.md(원격 접속 기능 삭제), 2026-12-01-native-editor-original-defaults.md, 2026-12-13-native-terminal-bold-italic-face.md, 2026-12-03-native-completion-tab-original.md, 2026-12-14-native-fix-session-instructions.md 7·10·14·15·19절, 2026-12-22-native-direct-release-without-beta.md, ${ROOT}/docs/handoff/native-completion/06-decisions.md.
글꼴 렌더링 방식(WebKit 과 egui 의 안티앨리어싱, 힌팅)의 차이와 1px 미만의 반올림 차이도 적지 않습니다.
`;

const METHOD = `
# 방법
1. 이 영역에서 사용자가 실제로 보는 화면과 상태를 먼저 목록으로 만듭니다(기본, 내용이 많을 때, 비었을 때, 불러오는 중, 오류, hover, 선택, 포커스, 비활성, 좁은 폭).
2. 화면마다 요소를 나눠 원본의 className 과 CSS 를 실제 값(px, 색 토큰, 글꼴 크기·굵기·줄 높이, 모서리, 테두리, 그림자, 간격, 정렬, 넘침 처리, 커서, 전환 시간)으로 풀고, native 의 상수와 그리기 코드의 값과 나란히 놓습니다. 원본 구성요소가 공용 부품(shared/ui)을 쓰면 그 부품의 기본 class 와 합쳐진 최종 값을 봅니다(tailwind-merge 로 뒤의 class 가 이김).
3. 동작도 봅니다: 클릭·더블클릭·끌기·휠, 누를 수 있는 범위, 툴팁 유무와 문구, 키보드로 옮기는 순서, 스크롤, 문구(문구 키가 같은지), 빠진 요소.
4. 앞선 lane 이 이미 재서 맞춘 것은 다시 의심하지 않아도 되지만, QA 문서의 "남은 것", "원본과 다르게 둔 점", "테스트 부채"에 적힌 눈에 보이는 차이는 지금 코드에 남아 있는지 확인해 남아 있으면 적습니다.
5. 두드러짐(prominence)은 이렇게 나눕니다. high: 앱을 켜고 평소처럼 쓰면 바로 보이거나 하려던 동작이 되지 않음. medium: hover·포커스·보조 화면에서 보이거나 나란히 비교하면 보임. low: 재 봐야 아는 1~2px 이나 드문 상태.
6. 같은 원인으로 여러 곳이 다르면 sharedCause 에 같은 이름을 적습니다.
7. 비교한 화면과 요소 수를 coverage 에, 시간이나 자료 때문에 보지 못한 화면을 notCovered 에 빠짐없이 적습니다. 보지 않은 것을 같다고 적지 않습니다.
`;

const LOCATION = {
  type: "object",
  properties: {
    file: { type: "string" },
    line: { type: "integer" },
    value: { type: "string" },
  },
  required: ["file", "line", "value"],
};
const FINDING = {
  type: "object",
  properties: {
    id: { type: "string" },
    screen: { type: "string" },
    element: { type: "string" },
    kind: {
      type: "string",
      enum: [
        "layout",
        "color",
        "typography",
        "icon",
        "state",
        "text",
        "behavior",
        "missing",
        "extra",
      ],
    },
    original: LOCATION,
    native: LOCATION,
    visibleEffect: { type: "string" },
    prominence: { type: "string", enum: ["high", "medium", "low"] },
    certainty: { type: "string", enum: ["certain", "uncertain"] },
    knownCandidate: { type: "boolean" },
    sharedCause: { type: "string" },
    fix: { type: "string" },
  },
  required: [
    "id",
    "screen",
    "element",
    "kind",
    "original",
    "native",
    "visibleEffect",
    "prominence",
    "certainty",
    "knownCandidate",
    "sharedCause",
    "fix",
  ],
};
const COMPARE_SCHEMA = {
  type: "object",
  properties: {
    area: { type: "string" },
    coverage: {
      type: "array",
      items: {
        type: "object",
        properties: {
          screen: { type: "string" },
          elementsCompared: { type: "integer" },
          note: { type: "string" },
        },
        required: ["screen", "elementsCompared", "note"],
      },
    },
    notCovered: { type: "array", items: { type: "string" } },
    findings: { type: "array", items: FINDING },
  },
  required: ["area", "coverage", "notCovered", "findings"],
};

const CAPTURES = `
# 캡처 비교
원본 앱과 native 앱을 같은 크기(1400x900, 배율 1)로 찍은 그림이 있습니다. 코드를 보기 전에 먼저 봅니다.
- 원본: ${PARITY}/shots/old/<이름>.png, native: ${PARITY}/shots/native/<이름>.png 와 .json(그려진 글자마다 text, rect, size, color)
- 비교: python3 ${ROOT}/docs/utils/2026-12-22-native-screen-driver/compare.py <원본> <native> --box x0,y0,x1,y1 --spans --zoom 2 --out ${PARITY}/lanes/editor-audit/compare/<이름>-<상자>.png 를 실행하고 만든 그림을 Read 로 봅니다. 200~600px 상자를 확대해서 봅니다. 출력의 rows·columns 는 글자와 선이 있는 행·열의 좌표입니다.
- 결함으로 보지 않는 것: 색이 1~2 단계 다른 것(색 프로필. 색은 코드의 색 키로 비교), 원본이 배율 1 에서 글자 폭을 정수로 반올림해(8.0 대 7.83) 가로로 조금씩 밀리는 것, 열린 탭·문제 수처럼 상태가 다른 것, 원본 캡처에 hover 가 적용되지 않은 것.
- 이미 원인을 찾아 다른 lane 이 고치는 것: 글자가 전체적으로 굵고 밝은 것(egui 글자 농도), TypeScript 문제가 표시되지 않는 것(LSP 능력 선언), 팔레트가 열리면 뒤가 흐려지는 것, 버튼 글자가 1~2px 위에 있는 것.
`;

const AREAS = {
  editorBody: {
    title:
      "편집기 본문: breadcrumb, 줄 번호와 여백 칸, 접기 단추, 첫 줄의 세로 위치, 줄 높이, 현재 줄 강조, 선택과 여러 커서, 커서 모양과 깜박임, 같은 글자 강조, 괄호 짝과 괄호 색, 들여쓰기 안내선, 공백 표시, 구문 색과 semantic 색, 밝은 테마의 구문 색",
    captures:
      "02-editor-ts, 03-editor-rust, 50-markdown-source, 54-json, 70-light-editor, 65-split-right",
    native:
      "taide-native-ui: editor-paint.rs, editor-geometry.rs, editor-gutter.rs, editor-caret.rs, editor-brackets.rs, editor_surface.rs, editor-display.rs / taide-native-app: breadcrumb-menu.rs, domains/editor.rs, editor-syntax*.rs",
    known:
      "missed-editor-1(현재 줄 강조가 줄 번호 칸까지 이어지고 선택 중에도 남음), missed-editor-2(선택 모서리), missed-editor-3·4(breadcrumb 마지막 구간의 굵기와 hover). 본문 첫 줄이 native 에서 2px 아래(y 109 대 107). 밝은 테마 캡처에서 원본의 키워드 색이 본문색으로 보이는데 원본이 늘 그런지 전환 직후라 그런지 코드로 판단",
  },
  editorMarks: {
    title:
      "편집기의 표시와 스크롤: minimap, 세로·가로 스크롤 막대와 overview ruler, 고정 줄(sticky scroll), Git 변경 막대, 문제 밑줄(오류·경고·정보·힌트)과 불필요한 코드 흐리게 하기, 찾기 일치 강조, code lens, inlay hint, blame 줄, 인라인 AI 제안과 편집 칸, snippet 자리 표시, 충돌 구역 표시, 편집기 아래와 위의 안내 띠(읽기 전용, 큰 파일, 오류, 적재 중)",
    captures:
      "02-editor-ts, 03-editor-rust, 04-problems, 46-find-replace, 54-json, 70-light-editor",
    native:
      "taide-native-ui: editor-minimap*.rs, editor-scroll*.rs, editor-sticky-scroll.rs, editor-code-lenses.rs, editor-inline-suggest*.rs, editor-ai-edit.rs, editor-message.rs, error-boundary.rs, conflict_banner.rs / taide-native-app: git-blame.rs, file-loading.rs, domains/editor.rs",
    known:
      "terminalPreview-17(읽기 전용 띠)과 git-18(blame 줄)은 다른 묶음이 고치므로 적지 않음",
  },
  editorWidgets: {
    title:
      "편집기 위에 뜨는 것: 찾기·바꾸기 창, 제안 목록과 설명 칸, hover, 서명 도움말, 이름 바꾸기 입력, 참조·정의 peek, 전구와 코드 동작 메뉴, 우클릭 메뉴, 줄 이동, 메시지 풍선, 키 입력 대기 표시",
    captures: "46-find-replace",
    native:
      "taide-native-ui: editor-find*.rs(이름은 rg 로 찾음), editor-completion.rs, editor-documentation.rs, editor-signature*.rs, editor-rename.rs, editor-locations.rs, editor-message.rs, status-chord.rs / taide-native-app: lsp-editor-*.rs",
    known:
      "46-find-replace 캡처에서 찾기 창이 원본보다 약 120px 오른쪽(원본은 minimap 왼쪽에서 끝나고 native 는 minimap 을 덮음), 약 8px 아래에 있고, 네 모서리가 둥글고, 입력 글자가 세로 가운데가 아니라 위에 붙고, 입력 칸 테두리·초점 테두리와 단추 간격이 다름. 정확한 값을 원본(Monaco findWidget.css, findWidget.js 의 폭·위치 계산)과 함께 적습니다. F8 문제 위젯(sidebarPanels-12·13)은 다른 묶음",
  },
};

const compare = (key) => {
  const area = AREAS[key];
  return agent(
    `${BACKGROUND}
${CAPTURES}
# 맡은 영역: ${area.title}
- 볼 캡처: ${area.captures}
- 원본에서 볼 곳: ${OLD}/src/shared/lib/monaco(옵션과 테마), ${OLD}/src/features/editor, ${OLD}/src/widgets/editor-pane, ${ROOT}/node_modules/monaco-editor/esm(옵션 기본값과 위젯 CSS)
- native 에서 볼 곳: ${area.native}
- 이미 알고 있는 후보: ${area.known}. 지금 코드에 그대로인지 확인해 값을 채워 findings 에 넣고 knownCandidate 를 true 로 둡니다(다른 묶음이라고 적은 것은 넣지 않음).
${METHOD}
finding id 는 "${key}-1" 처럼 영역 키와 번호로 적습니다. 두드러짐이 높은 것부터 적습니다. fix 에는 고칠 native 파일과 넣을 값을 적습니다.`,
    {
      label: "compare:" + key,
      phase: "Compare",
      schema: COMPARE_SCHEMA,
      model: "opus",
      effort: "xhigh",
    },
  );
};

phase("Compare");
const outcome = [];
for (const key of Object.keys(AREAS)) {
  const result = await compare(key);
  log(
    key +
      ": " +
      (result
        ? "차이 " +
          result.findings.length +
          "건, 보지 못한 것 " +
          result.notCovered.length +
          "건"
        : "실패"),
  );
  outcome.push({ key, result });
}
return outcome;
