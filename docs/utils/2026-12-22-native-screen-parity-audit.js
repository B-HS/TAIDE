export const meta = {
  name: "native-screen-parity-audit",
  description:
    "정식 출시 전 주요 화면 원본 대조: 영역 6개를 코드로 비교하고 다른 모델이 반증 검증(읽기 전용)",
  phases: [
    {
      title: "Compare",
      detail: "원본 화면 코드와 native 그리기 코드를 요소마다 대조",
      model: "opus",
    },
    {
      title: "Verify",
      detail: "찾은 차이를 영역 두 개씩 반증 검증",
      model: "sonnet",
    },
  ],
};

const ROOT = "/Users/hyunseokbyun/development/TAIDE";
const OLD = "/Users/hyunseokbyun/development/TAIDE-lanes/old-taide";
const UI = ROOT + "/native/taide-native-ui/src";
const APP = ROOT + "/native/taide-native-app/src";
const QA = ROOT + "/docs/quality-assurance";
const ACK = ROOT + "/docs/acknowledge";

const BACKGROUND = `
당신은 TAIDE(macOS 데스크톱 IDE)의 화면 대조 검토자입니다. 한국어 존댓말, 이모지 금지.

# 배경
TAIDE 는 Tauri + React/TypeScript 앱(원본, v0.3.0)을 Rust(egui)로 옮긴 native 앱입니다. 곧 정식 출시하고, 사용자는 출시된 앱을 실사용하며 처음으로 화면을 직접 확인합니다. 그 전에 주요 화면이 원본과 눈에 띄게 다른 곳을 찾아 고치려고 합니다.
- native 코드: ${UI}(화면), ${APP}(앱 연결). 원본 코드: ${OLD}/src(React, Tailwind), ${OLD}/src-tauri, 공용 스타일 ${OLD}/src/shared/styles/global.css.
- 원본이 쓴 라이브러리(Monaco, Radix, react-resizable-panels, cmdk, sonner, Tailwind)의 소스와 CSS 는 ${ROOT}/node_modules 에 있습니다.
- 사용자는 작은 어긋남도 직접 짚어 왔습니다(버튼 글자 쏠림, 분할선 색, 메뉴 아이콘 정렬, 커서, 빈 화면의 가운데 정렬). 한 곳이 다르면 같은 종류 전체를 봅니다.

# 절대 규칙
- 읽기 전용입니다. 파일을 만들거나 고치지 않고, git 상태를 바꾸지 않고, cargo·bun·GUI·네트워크를 실행하지 않습니다. 읽기는 Read·Grep·Glob 과 한 줄짜리 rg, ls, sed -n, git log/show 만 씁니다. 다른 에이전트를 띄우지 않습니다.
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
const VERIFY_SCHEMA = {
  type: "object",
  properties: {
    verdicts: {
      type: "array",
      items: {
        type: "object",
        properties: {
          id: { type: "string" },
          verdict: {
            type: "string",
            enum: ["confirmed", "refuted", "uncertain"],
          },
          reason: { type: "string" },
          correction: { type: "string" },
          prominence: { type: "string", enum: ["high", "medium", "low"] },
          conflictsWithDecision: { type: "string" },
          duplicateOf: { type: "string" },
          filesToChange: { type: "array", items: { type: "string" } },
        },
        required: [
          "id",
          "verdict",
          "reason",
          "correction",
          "prominence",
          "conflictsWithDecision",
          "duplicateOf",
          "filesToChange",
        ],
      },
    },
    missed: { type: "array", items: FINDING },
  },
  required: ["verdicts", "missed"],
};

const AREAS = {
  shell: {
    title:
      "셸: 제목 줄, rail, 사이드바 머리, 탭 줄, slot 과 분할, 상태바, 환영 화면, 대화상자, toast",
    original:
      "src/widgets/app-shell, app-sidebar, window-chrome, editor-area, welcome, app-toaster, system-usage-modal, auxiliary-window-shell, task-runner, src/features/shell-slot, split, tab, project, welcome, window, src/shared/ui",
    native:
      "taide-native-ui: shell.rs, project-rail.rs, project-group-dialog.rs, project-display-dialog.rs, welcome.rs, split.rs, sash.rs, tab-drag.rs, toast*.rs, status-chord.rs, system-usage-view.rs, close-dialog.rs, delete-dialog.rs, open-path-dialog.rs, modal.rs, ui-*.rs, tooltip*.rs, centered-stack.rs, surfaces/, intents/ / taide-native-app: domains/shell.rs, application.rs",
    qa: "2026-12-22-native-lane-fix-desktop-20-shell-tabs-rail.md, 2026-12-16-native-lane-fix-desktop-17-button-sweep.md, -centered-states.md, -scrollbars.md, 2026-12-16-native-lane-fix-desktop-16-menus.md, -slot-drag.md, 2026-12-15-native-lane-fix-desktop-13-buttons.md, -empty-states.md, 2026-12-15-native-lane-fix-desktop-10-visual.md, 2026-12-14-native-lane-fix-desktop-6-welcome.md, 2026-12-14-native-lane-fix-desktop-5-visual.md",
    known:
      "탭 줄과 rail 의 + 버튼 hover 배경, 탭 줄 빈 곳의 배경색(테마 47개 중 14개에서 다름), + 칸의 우클릭 범위(원본 32x36, native 24x24), 최근 프로젝트 안내 글과 경로 사이 간격, 이름 글을 눌러도 버튼·입력이 반응하지 않는 것(원본은 label 이 입력과 이어짐)",
  },
  terminalPreview: {
    title:
      "터미널과 에이전트 표시, 미리보기(마크다운, 이미지, SVG, CSV·시트, 프레젠테이션, HWP, HTML, 미디어, 바이너리 안내)",
    original:
      "src/widgets/terminal-pane, preview-pane, claude-diff-pane, src/features/terminal, preview, src/shared 의 xterm·미리보기 설정",
    native:
      "taide-native-ui: terminal_surface.rs, preview.rs, preview_presentation.rs, preview_spreadsheet*.rs, presentation.rs, editor-markup*.rs / taide-native-app: preview*.rs, preview_*.rs, terminal*.rs, domains/ 아래 터미널·미리보기",
    qa: "2026-12-22-native-lane-fix-desktop-20-dialogs-previews.md, 2026-12-15-native-lane-fix-desktop-12-scrollbar.md, 2026-12-16-native-lane-fix-desktop-17-scrollbars.md, 2026-12-13-native-lane-rw-fix-terminal-input.md, 2026-12-15-native-lane-fix-desktop-13-empty-states.md",
    known: "없음(직접 찾습니다)",
  },
  sidebarPanels: {
    title: "사이드바 패널: 탐색기, 검색 패널과 검색 편집기, outline, Problems",
    original:
      "src/widgets/explorer, search-panel, search-editor, outline-panel, problems-panel, src/features/explorer, search, outline, problems, src/shared/ui",
    native:
      "taide-native-ui: explorer.rs, explorer-toolbar.rs, explorer-git-decorations.rs, search-panel.rs, search-results.rs, file-group-header.rs, symbol-outline.rs, symbol-sidebar.rs, symbol-navigation.rs, editor-problems.rs, icons.rs, glyph-icons.rs, lucide-icons.rs / taide-native-app: problems.rs, 탐색기·검색 연결",
    qa: "2026-12-22-native-lane-fix-desktop-20-dialogs-previews.md, 2026-12-16-native-lane-fix-desktop-17-button-sweep.md, 2026-12-15-native-lane-fix-desktop-13-empty-states.md, 2026-12-13-native-lane-fix-desktop-ui-click.md, 2026-12-14-native-lane-fix-desktop-3-visual.md",
    known: "없음(직접 찾습니다)",
  },
  git: {
    title:
      "Git: 변경 목록, 커밋 입력, 그래프, stash, 태그·브랜치 대화상자, 커밋 상세, 파일 이력, diff 보기, 충돌 띠",
    original:
      "src/widgets/git-panel, commit-file-diff, diff-pane, file-history, src/features/git, src/shared/ui",
    native:
      "taide-native-ui: git-scm.rs, git-scm-model.rs, git-graph.rs, git-commit.rs, git-commit-detail.rs, git-history.rs, git-branch.rs, git-diff.rs, diff-view.rs, conflict_banner.rs, sash.rs / taide-native-app: domains 의 git 연결",
    qa: "2026-12-22-native-lane-fix-desktop-20-git-panels.md, -overlays.md, 2026-12-16-native-lane-fix-desktop-16-slot-drag.md, 2026-12-16-native-lane-fix-desktop-17-button-sweep.md, 2026-12-15-native-lane-fix-desktop-14-dividers.md",
    known:
      "diff 분할선의 최소 폭(원본 양쪽 100px)과 두 번 클릭하면 가운데로 돌아가는 동작",
  },
  settings: {
    title:
      "설정 화면 전체 section, 키 바인딩 편집기, 테마 편집기와 색 선택기, 스니펫 편집기, 플러그인 목록, 명령 팔레트와 빠른 열기",
    original:
      "src/widgets/settings-view, keybindings-editor, theme-editor, snippet-editor, plugin-manager, command-palette, src/features/settings, theme, snippet, plugin, command-palette, src/shared/ui",
    native:
      "taide-native-ui: settings-*.rs, keybinding-*.rs, theme-*.rs, snippet-*.rs, command-palette*.rs, ui-command-list.rs, ui-switch.rs, ui-checkbox.rs, ui-dialog.rs, ui-popover.rs / taide-native-app: settings-ports.rs, domains 의 설정 연결",
    qa: "2026-12-22-native-lane-fix-desktop-20-dialogs-previews.md, 2026-12-16-native-lane-fix-desktop-17-button-sweep.md, -scrollbars.md, 2026-12-14-native-lane-fix-desktop-5-settings.md, 2026-12-13-native-lane-fix-desktop-ui-layout.md, 2026-12-15-native-lane-ai-providers-native-ui.md",
    known:
      "테마 편집기 이름·토큰 검색 입력과 색 선택기 hex 입력의 크기, 이름 글을 눌러도 버튼·입력이 반응하지 않는 것(원본은 label 이 입력과 이어짐)",
  },
  editor: {
    title:
      "편집기 영역: breadcrumb, 줄 번호와 여백, 현재 줄, 선택과 강조, 괄호, 들여쓰기 안내선, minimap, 스크롤 막대, 고정 줄, 접기, 찾기 위젯, 제안 목록, hover, 서명 도움말, 이름 바꾸기, 참조·문제 peek, 인라인 AI 편집과 제안, blame, code lens, inlay hint, 파일 안내 화면(큰 파일, 오류, 적재 중)",
    original:
      "src/widgets/editor-pane, app-file-pane, src/features/editor, src/shared/lib/monaco(옵션과 테마), node_modules/monaco-editor 의 위젯 CSS 와 기본값",
    native:
      "taide-native-ui: editor-*.rs, editor_surface.rs, font-families.rs, ui-scroll.rs / taide-native-editor / taide-native-app: domains/editor.rs, editor-*.rs",
    qa: "2026-12-22-native-lane-fix-desktop-20-overlays.md, 2026-12-16-native-lane-fix-desktop-16-cursors-keys.md, 2026-12-15-native-lane-fix-desktop-12-cursor.md, 2026-12-15-native-lane-fix-desktop-10-visual.md, 2026-12-14-native-lane-fix-desktop-3-visual.md, 2026-12-13-native-lane-rw-fix-editor-core.md",
    known: "없음(직접 찾습니다)",
  },
};
const PAIRS = [
  ["shell", "terminalPreview"],
  ["sidebarPanels", "git"],
  ["settings", "editor"],
];

const compare = (key) => {
  const area = AREAS[key];
  return agent(
    `${BACKGROUND}
# 맡은 영역: ${area.title}
- 원본에서 볼 곳(${OLD} 기준): ${area.original}
- native 에서 볼 곳: ${area.native}
- 앞선 lane 의 QA 문서(${QA} 아래): ${area.qa}
- 이미 알고 있고 고치기로 한 후보: ${area.known}. 이 후보는 지금 코드에 그대로인지 확인해 원본과 native 의 값을 채워 findings 에 넣고 knownCandidate 를 true 로 둡니다.
${METHOD}
finding id 는 "${key}-1" 처럼 영역 키와 번호로 적습니다. 두드러짐이 높은 것부터 적습니다.`,
    {
      label: "compare:" + key,
      phase: "Compare",
      schema: COMPARE_SCHEMA,
      model: "opus",
      effort: "xhigh",
    },
  );
};

const verify = (keys, results) =>
  agent(
    `${BACKGROUND}
# 할 일: 반증 검증
다른 검토자가 찾은 화면 차이를 하나씩 틀렸다고 가정하고 확인합니다. 영역: ${keys.map((key) => AREAS[key].title).join(" / ")}
finding 마다 원본과 native 파일을 직접 열어 다음을 봅니다.
- 인용한 값이 맞는지(다른 class 나 공용 부품이 덮어쓰는지, native 의 값이 공용 도우미·테마·egui 기본값으로 다른 곳에서 정해지는지, 다른 요소를 비교했는지).
- 실제로 그 상태가 화면에 나오는지(호출되지 않는 코드, 조건이 다른 경우).
- 위의 "이미 정한 원본과 다름"이나 QA 문서에 일부러 다르게 둔 이유가 적혀 있는지. 있으면 conflictsWithDecision 에 문서와 절을 적고 refuted 로 둡니다.
- 두드러짐이 과장되거나 축소됐는지.
확인되면 confirmed, 틀렸으면 refuted, 코드만으로 정할 수 없으면 uncertain 입니다. 값이 틀렸지만 차이는 맞으면 confirmed 로 두고 correction 에 바른 값을 적습니다. 같은 차이가 두 번 적혔으면 duplicateOf 에 남길 id 를 적습니다. filesToChange 에는 고쳐야 할 native 파일을 적습니다. 해당 없는 문자열 칸은 빈 문자열로 둡니다. 모든 finding 에 판정을 하나씩 돌려줍니다.
끝으로 두 영역에서 가장 자주 보는 화면을 골라 직접 몇 요소를 대조하고, 검토자가 놓친 차이가 있으면 missed 에 적습니다(id 는 "missed-<영역키>-번호").

# finding 목록
${JSON.stringify(results.map((result) => ({ area: result.area, notCovered: result.notCovered, findings: result.findings })))}`,
    {
      label: "verify:" + keys.join("+"),
      phase: "Verify",
      schema: VERIFY_SCHEMA,
      model: "sonnet",
      effort: "xhigh",
    },
  );

const outcome = await pipeline(
  PAIRS,
  async (_, keys) => {
    const results = [];
    for (const key of keys) {
      const result = await compare(key);
      log(
        key +
          ": " +
          (result
            ? "차이 " +
              result.findings.length +
              "건, 화면 " +
              result.coverage.length +
              "개"
            : "실패"),
      );
      if (result) results.push({ ...result, area: key });
    }
    return results;
  },
  async (results, keys) => {
    if (!results.length) return { keys, results, verification: null };
    const verification = await verify(keys, results);
    if (verification) {
      const count = (verdict) =>
        verification.verdicts.filter((item) => item.verdict === verdict).length;
      log(
        keys.join("+") +
          ": 확인 " +
          count("confirmed") +
          ", 반박 " +
          count("refuted") +
          ", 미정 " +
          count("uncertain") +
          ", 놓친 것 " +
          verification.missed.length,
      );
    }
    return { keys, results, verification };
  },
);
return outcome;
