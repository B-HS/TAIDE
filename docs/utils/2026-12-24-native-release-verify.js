export const meta = {
  name: "native-release-verify",
  description:
    "출시 직전 재확인: 영역마다 실제 앱을 창 없이 눌러 고친 결함이 사라졌는지와 새로 생긴 결함이 없는지 확인(제품 코드 읽기 전용)",
  phases: [
    {
      title: "Wait",
      detail: "모든 병합이 끝났다는 신호를 기다림",
      model: "sonnet",
    },
    {
      title: "Recheck",
      detail: "고친 결함을 다시 누르고 주요 흐름을 훑음",
      model: "opus",
    },
    {
      title: "Confirm",
      detail: "새로 찾은 결함을 다른 작업자가 재현",
      model: "sonnet",
    },
  ],
};

const ROOT = "/Users/hyunseokbyun/development/TAIDE";
const LANES = "/Users/hyunseokbyun/development/TAIDE-lanes";
const OLD = LANES + "/old-taide";
const PARITY = LANES + "/parity";
const DRIVER_DOCS = ROOT + "/docs/utils/2026-12-22-native-screen-driver";
const DRIVER_TARGET = LANES + "/targets/parity-driver";
const FINDINGS = ROOT + "/docs/utils/2026-12-13-native-fix-lanes/findings";
const QA = ROOT + "/docs/quality-assurance";
const ACK = ROOT + "/docs/acknowledge";

const folder = (key) => PARITY + "/lanes/verify-" + key;

const BACKGROUND = (key) => `
당신은 TAIDE(macOS 데스크톱 IDE)의 출시 전 기능 점검자입니다. 한국어 존댓말, 이모지 금지.

# 배경
TAIDE 는 Tauri + React 앱(원본, v0.3.0)을 Rust(egui)로 옮긴 native 앱입니다. 곧 정식 출시합니다. 단위 검사는 모두 통과하지만, 메인이 실제로 눌러 보니 정의로 이동이 안 되고 터미널 끌기 선택이 안 되는 결함이 나왔습니다. 검사가 가짜 서버나 함수 직접 호출만 써서 놓친 것입니다. 같은 종류의 결함을 출시 전에 찾는 것이 목적입니다.
- native 코드: ${ROOT}/native/taide-native-{app,ui,editor,syntax,terminal}, 공용 ${ROOT}/crates. 원본 코드: ${OLD}/src(React), ${OLD}/src-tauri.
- 원본이 쓴 라이브러리(Monaco, xterm 등)의 소스: ${ROOT}/node_modules
- 앞선 점검 결과: ${QA}/2026-12-23-native-driver-smoke.md, ${QA}/2026-12-23-native-function-audit.md. 재현 순서와 원인의 전문은 ${FINDINGS}/2026-12-23-function-audit.json 에 있습니다.
- 그 뒤 lane 이 고친 기록: ${QA}/2026-12-23-native-lane-fix-desktop-{27,28,30,31,32,33,34,35,36,37,38}-*.md, 마지막 7건은 ${QA}/2026-12-24-native-fix-39.md 와 ${ROOT}/docs/bug/2026-12-24-native-*.md. "원본과 다르게 둔 점"과 "남은 것"은 결함으로 다시 적지 않습니다.

# 도구
창 없는 드라이버가 실제 앱을 돌립니다. 사용법은 ${DRIVER_DOCS}/README.md, 시나리오 예시는 ${DRIVER_DOCS}/scenarios 와 ${PARITY}/lanes/self-test/scenarios 에 있습니다. 실행 파일은 이미 빌드돼 있습니다. cargo 를 실행하지 않습니다.
- 실행: bash ${DRIVER_DOCS}/shot.sh ${PARITY} verify-${key} ${DRIVER_TARGET} ${folder(key)}/scenarios/<이름>.json
- 결과: ${folder(key)}/shots 의 PNG 와 JSON. PNG 는 Read 로 직접 봅니다. JSON 에 글자가 있어도 화면에서 가려졌을 수 있습니다.
- 표본 프로젝트: ${folder(key)}/play(당신만 쓰는 복사본, 고쳐도 됨). 시나리오의 open 에 이 경로를 넣습니다. 더 필요한 파일과 폴더, git 저장소는 ${folder(key)}/ 아래에 만듭니다.
- 앱 데이터 폴더는 shot.sh 가 실행마다 새로 만듭니다. 재시작을 볼 때는 shot.sh 가 만든 run.json 을 복사해 steps 만 바꾸고 실행 파일을 직접 부르면 데이터가 이어집니다.
- 한 번 실행은 300초 안에 끝나야 합니다. 앱이 멈추면 시나리오를 나눕니다.

# 절대 규칙
- 제품 코드와 저장소 파일을 만들거나 고치지 않습니다. git 상태를 바꾸는 명령은 ${folder(key)}/ 아래에 직접 만든 저장소에서만 씁니다. 쓰기는 ${folder(key)}/ 아래에만 합니다.
- ${PARITY}/sample, ${PARITY}/native-data-base, ${PARITY}/shots, 다른 lane 의 폴더는 읽기만 합니다.
- 휴지통으로 보내는 삭제, 클립보드 복사·붙여넣기, 네트워크, 실제 API key, 언어 서버 설치 단추, 외부 앱 열기(Finder, 브라우저)는 누르지 않습니다. 원격 저장소가 필요하면 ${folder(key)}/ 아래의 로컬 bare 저장소를 씁니다.
- 터미널에서는 맨 먼저 " unset HISTFILE" 을 입력하고, 표본 폴더 안에서 되돌릴 수 있는 명령만 씁니다. 사용자 설정(~/.zshrc, ~/.gitconfig 등)을 고치지 않습니다.
- .env, secrets/, 키 파일은 읽지 않습니다. 다른 에이전트를 띄우지 않습니다. 당신이 띄우지 않은 프로세스를 끝내지 않습니다.
- rm -rf 는 사용자의 금지 규칙이라 쓰지 않습니다(script 안에서도). 폴더를 되돌리려면 새 이름으로 다시 만듭니다. git merge 와 git rebase 명령은 사용자 확인 창을 띄우므로 표본을 만들 때 쓰지 않습니다. 앱 안에서 누르는 병합은 괜찮습니다.
- 도구가 거절한 일을 다른 방법으로 비켜 가지 않습니다. 못 한 것은 notCovered 에 적습니다.

# 결함으로 적지 않는 것
- 다음 버전으로 넘긴 것: ${QA}/2026-12-23-native-function-audit.md 3절.
- 이미 정한 원본과의 차이: ${ACK}/2026-12-14-native-text-preview-default-editor.md, 2026-12-15-native-menu-icons-removed.md, 2026-12-15-native-slot-header-drag.md, 2026-12-15-native-ai-providers-anthropic-gemini.md, 2026-12-16-native-shortcut-new-commands.md, 2026-12-14-native-remote-removal.md, 2026-12-01-native-editor-original-defaults.md, 2026-12-14-native-fix-session-instructions.md, 2026-12-22-native-direct-release-without-beta.md
- 1~2px 차이, 색 한두 단계, 글꼴 렌더링 차이. 이번에는 화면 맞춤이 아니라 기능을 봅니다.
- 드라이버의 한계로 생긴 것(창 제목 줄, WKWebView, 네이티브 메뉴, 클립보드). 앱의 결함인지 드라이버 탓인지 코드로 확인합니다.
`;

const METHOD = `
# 방법
1. 아래 "다시 확인할 결함"을 하나씩 같은 순서로 다시 눌러 봅니다. 앞선 재현 시나리오(${PARITY}/lanes/audit-*/scenarios, 읽기 전용)를 복사해 open 경로를 당신의 표본으로 바꿔 씁니다. 결과를 checks 에 fixed, still, partial, unknown 가운데 하나로 적고 근거(PNG 경로, 파일 내용)를 답니다.
2. 이어서 이 영역의 주요 흐름을 처음부터 끝까지 한 번 훑습니다. 여러 작업이 합쳐지며 새로 깨진 것을 찾는 것이 목적입니다. 새 결함만 findings 에 적습니다. 두 번 이상 재현한 것만 적습니다.
3. 예상과 다르면 원본 코드로 맞는 동작을 확정하고 native 코드에서 원인을 찾습니다.
4. severity: blocker 는 기능이 안 되거나 데이터를 잃거나 앱이 멈춤. noticeable 은 평소에 쓰면 바로 눈에 띔. minor 는 드문 조건.
5. 40분 안에 끝냅니다. 못 본 것은 notCovered 에 적습니다. 하지 않은 것을 정상이라고 적지 않습니다.
6. 진행하며 $FOLDER/findings.json 에 적어 둡니다.
`;

const FINDING = {
  type: "object",
  properties: {
    id: { type: "string" },
    title: { type: "string" },
    scenario: {
      type: "string",
      description: "재현하는 시나리오 파일의 절대 경로. 없으면 빈 문자열",
    },
    steps: { type: "string" },
    expected: { type: "string", description: "원본 동작과 근거(파일:줄)" },
    actual: {
      type: "string",
      description: "native 의 결과와 근거(PNG 경로 또는 파일 내용)",
    },
    cause: {
      type: "string",
      description: "native 의 원인(파일:줄). 모르면 어디까지 봤는지",
    },
    fix: { type: "string" },
    severity: { type: "string", enum: ["blocker", "noticeable", "minor"] },
    certainty: { type: "string", enum: ["certain", "uncertain"] },
  },
  required: [
    "id",
    "title",
    "scenario",
    "steps",
    "expected",
    "actual",
    "cause",
    "fix",
    "severity",
    "certainty",
  ],
};
const CHECK = {
  type: "object",
  properties: {
    id: { type: "string" },
    result: { type: "string", enum: ["fixed", "still", "partial", "unknown"] },
    evidence: { type: "string" },
  },
  required: ["id", "result", "evidence"],
};
const AUDIT_SCHEMA = {
  type: "object",
  properties: {
    area: { type: "string" },
    checks: { type: "array", items: CHECK },
    covered: { type: "array", items: { type: "string" } },
    notCovered: { type: "array", items: { type: "string" } },
    findings: { type: "array", items: FINDING },
  },
  required: ["area", "checks", "covered", "notCovered", "findings"],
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
            enum: ["confirmed", "refuted", "duplicate", "unverified"],
          },
          severity: {
            type: "string",
            enum: ["blocker", "noticeable", "minor"],
          },
          evidence: { type: "string" },
          duplicateOf: { type: "string" },
        },
        required: ["id", "verdict", "severity", "evidence", "duplicateOf"],
      },
    },
  },
  required: ["verdicts"],
};

const AREAS = {
  explorer: "탐색기와 파일, 검색과 이동, 아웃라인, 명령 팔레트, 빠른 열기",
  git: "Git 변경, 줄 스테이지와 해제, 이름 바뀐 파일, blame, diff, 충돌 해결, 브랜치와 기록, worktree, 바깥 변경 반영",
  editorKeys:
    "편집기 단축키, 찾기와 바꾸기, 줄 이동, 선택, 자동 들여쓰기, macOS 커서 키, 스크롤 막대와 minimap",
  documents:
    "문서의 저장과 수명, 저장하지 않은 내용의 보관과 복원, 종료, 미리보기 탭, 탭을 오갈 때의 초점, 바깥에서 바뀐 파일, BOM 과 CRLF, 이전 버전 데이터",
  language:
    "언어 기능(vtsls, rust-analyzer): 정의와 참조, 완성, 설명 창, 서명, 이름 바꾸기, 코드 동작과 import 정리, 진단, 타입 힌트, CodeLens, 색 견본",
  terminal:
    "터미널: 끌기 선택, 긴 출력, UTF-8 이 아닌 출력, 크기 변경, 이모지, 되돌려 보기 설정, 전체 화면 프로그램, 여러 개 열기, 재시작 복원",
  workspace:
    "프로젝트와 창 배치: 레일, 사이드바, 탭과 분할, 나란히 놓기, 없어진 폴더, 환영 화면, 재시작 복원, 두 번 누르기, 툴팁과 메뉴와 대화상자",
  settings:
    "설정 화면의 모든 항목과 저장, 단축키 편집기, 스니펫 편집기, 테마 편집기와 색 선택기, 좁은 창, 잘못된 settings.json",
  preview:
    "미리보기: Markdown, CSV, 이미지, HWP, 문서, PDF, JSON, 깨진 파일. 편집하면 따라 바뀌는지",
  languages3:
    "한국어·영어·일본어 세 언어로 주요 화면과 대화상자와 메뉴를 열어 글자의 높이와 잘림과 남은 번역 키를 봄",
};
const CHECKS = {
  explorer: [
    "explorer-1: 새 폴더를 만들거나 이름을 바꾼 뒤 트리가 포커스를 잃어, 이어서 누른 ⇧⌘N 이 새 폴더 대신 활성 탭을 새 창으로 옮기고 ⌘N 은 Untitled 탭을 엶",
    "explorer-2: 파일을 연 뒤 탐색기의 빈 곳을 눌러도 트리가 포커스를 받지 않아 화살표·F2·글자 찾기가 듣지 않고 ⌘N 이 Untitled 탭을 엶",
    "explorer-3: 탐색기 행을 누른 채 포인터가 6pt 넘게 움직이면 같은 행에서 놓아도 눌림으로 치지 않음",
    "search-1: 검색을 새로 실행해도 결과 목록이 이전 스크롤 위치에 머물러 첫 결과가 보이지 않음",
    'search-4: 편집하는 동안 아웃라인이 "이 파일에 심볼이 없습니다"로 비고 경로 표시줄의 심볼도 사라짐',
    "search-6: (영역 밖) 색 견본이 색 값의 첫 글자를 가리고 앞에는 빈칸이 하나 더 생김",
    "search-3: (영역 밖) 단축키 편집기의 행이 내용 폭으로 줄어들어 단축키·출처·변경 단추의 열이 맞지 않음",
  ],
  git: [
    "gitChanges-1: 프로젝트를 바꾸면 사이드바가 Git 보기에서 파일 보기로 돌아감",
    "gitChanges-2: 충돌 해결 대화상자가 왼쪽으로 치우치고, 영어에서는 Cancel 단추가 화면 밖으로 나감",
    "gitChanges-3: 이름을 바꾼 파일이 옛 경로로 표시되고 '파일 열기'가 실패함(원본 공용 코드와 같은 결함)",
    "gitChanges-4: 고친 묶음 안의 한 줄만 스테이지하면 옛 줄이 남고 새 줄이 엉뚱한 자리에 들어감(원본 공용 코드와 같은 결함)",
    "gitChanges-5: 커밋하지 않은 변경이 있는 파일에서 blame이 다른 줄의 커밋을 보여 줌(원본 공용 코드와 같은 결함)",
    "gitChanges-6: 우클릭 메뉴를 닫으면 앞서 누른 사이드바 단추의 툴팁이 저절로 떠서 남아 있음",
    "gitChanges-7: 변경이 없을 때 커밋하면 이유가 비어 있는 오류가 나옴(원본 공용 코드와 같은 결함)",
    'gitBranches-1: Git 단추를 누른 뒤 메뉴·대화상자·명령 팔레트를 닫으면 "Git" 툴팁이 브랜치 이름 위에 떠서, 다른 곳을 누를 때까지 사라지지 않음',
    "gitBranches-2: 다른 worktree가 쓰는 브랜치로 바꾸면 실패 안내가 뜨지만, 작업 폴더와 인덱스는 이미 그 브랜치 내용으로 바뀌어 있음(원본도 같음)",
    'gitBranches-3: worktree 폴더나 앱에서 "저장소 초기화"를 한 프로젝트는 밖에서 한 커밋·브랜치 변경이 Git 패널과 제목 줄에 반영되지 않음(원본도 같음)',
    'gitBranches-4: 브랜치와 같은 이름의 태그가 있으면 브랜치를 골라도 태그 커밋으로 detached HEAD가 되고 "전환했습니다"라고 안내함(원본도 같음)',
    "gitBranches-5: 메시지를 넣어 만든 태그가 커밋 그래프에 표시되지 않음(원본도 같음)",
    "gitBranches-6: 커밋하지 않은 변경 때문에 원격 브랜치 체크아웃이 실패해도 로컬 브랜치는 만들어진 채 남음(원본도 같음)",
  ],
  editorKeys: [
    "editorKeys-1: 찾기 창을 연 채 본문을 누르면 Escape가 듣지 않고, 본문에서 누르는 찾기 단축키가 모두 무시됨",
    "editorKeys-2: 여러 줄을 선택하고 ⌥⌘F를 누르면 초점이 찾기 칸이 아니라 바꾸기 칸에 감",
    "editorKeys-3: 들여쓴 줄에서 Enter를 두 번 누르면 빈 줄에 자동 들여쓰기 공백이 남음",
    "editorKeys-4: ⌃A ⌃E ⌃B ⌃F ⌃N ⌃P ⌃D ⌃H ⌃O 등 macOS 커서 키가 편집기에서 아무 일도 하지 않음",
  ],
  documents: [
    "editorFiles-1: diff·Welcome·열 수 없는 파일 탭에 갔다가 같은 파일 탭으로 돌아오면 편집기에 초점이 없어 입력이 사라짐",
    "editorFiles-2: 바깥에서 바뀐 파일을 다시 읽으면 커서가 관계없는 줄·열로 옮겨짐",
    "editorFiles-3: BOM 이 있는 파일의 맨 앞에 입력하고 저장하면 BOM 이 파일 중간에 남음",
    "editorFiles-4: 새 파일(Untitled) 탭과 settings.json 탭의 본문 위에 '활성 파일 없음' 줄이 보임",
    "editorFiles-8: 저장하지 않은 파일을 다른 칸에 하나 더 열면 새 탭에 저장 안 됨 표시가 없음",
    "editorFiles-9: 닫기 질문에서 저장이 실패하면 질문 창이 그대로 남아 있음",
    "migration-1: 프로젝트 밖 파일에 저장하지 않은 변경이 있으면 종료 처리가 실패함: 다른 초안의 마지막 입력을 잃고, 창 닫기·⌘Q·⇧⌘W는 안내 없이 무시됨",
    "migration-2: v0.3.0에서 명령·편집기 동작에 직접 지정한 단축키가 새 기본 키와 겹치면 새 기본 동작이 대신 실행됨",
    "migration-3: 언어가 일본어이면 일본어 글자가 영문·숫자보다 약 3pt 위에 떠서 섞인 문장이 어긋남",
    "r39-missing-root-draft: 앱을 켜 둔 채 프로젝트 폴더가 사라지면(표본 폴더의 이름을 바꿔 흉내 냄) 저장하지 않은 본문과 마지막 입력을 잃음. 고친 뒤에는 본문이 계속 보이고, 폴더를 되돌린 뒤 다시 켜면 이어짐",
    "r39-observation-queue: 열린 파일이 64개를 넘을 때 그 파일들이 한꺼번에 바뀌면 영어 오류 알림(native host command queue is full)이 뜸",
  ],
  language: [
    "language-4: CSS·SCSS·HTML과 언어 서버가 없는 TypeScript에서 F2로 이름을 바꾸면 저장 안 됨 표시가 생기지 않고, 다른 파일을 열면 바꾼 내용이 사라짐",
    'language-6: 미리보기로 A→B→A를 연 뒤 닫으면 "native editor: AttachedViews" 오류가 뜨고, "저장 안 함"으로 버린 내용이 다시 나타남',
    'language-1: Import 정리가 성공해도 "편집 내용을 적용하지 못했습니다" 오류 알림이 뜸',
    "language-3: 서명이 둘 이상인 함수의 서명 도움말이 260px 높이의 큰 상자로 뜨고 완성 목록에 가려짐",
    "language-2: 제안이 1~3건일 때 목록에 빈칸이 붙어 65px 높이로 뜨고, 화면 아래쪽에서는 입력 중인 줄에 겹침",
    "language-5: CSS·SCSS의 색 견본이 색 값의 첫 글자를 덮음",
    "r39-peek-find: 참조 미리보기(peek) 안에서 찾기 창을 연 뒤 본문을 누르면 Escape 와 찾기 옵션 단축키가 듣지 않음. 고친 뒤에는 첫 Escape 가 찾기 창을, 다음 Escape 가 미리보기를 닫음",
  ],
  terminal: [
    'terminal-1: 터미널에 출력이 약 3,000줄(창 폭 139칸 기준) 쌓이면 셸과 실행 중인 프로그램이 강제로 종료되고 화면이 "프로세스가 종료되었습니다"로 바뀜',
    "terminal-2: UTF-8이 아닌 글(EUC-KR 로그, 임의 바이트)이나 짧은 시간에 몰린 벨 문자를 출력하면 셸과 실행 중인 프로그램이 강제로 종료됨",
    'terminal-3: 설정에서 되돌려 보기 줄 수를 크게 두면(5만, 10만) 새 터미널이 하나도 열리지 않고 "terminal grid exceeds its admission budget"가 나옴',
    "terminal-4: 이미 열린 터미널로 돌아오거나 다시 시작했을 때 터미널이 키보드 초점을 받지 못해 입력한 글자가 사라지거나 사이드바에서 실행됨",
    "terminal-5: 터미널 폭이 줄면(분할, 칸·사이드바 경계 끌기) 프롬프트 조각이 화면에 남고, 화면이 비어 있는데도 위쪽 줄이 되돌려 보기로 밀려 사라짐",
    "terminal-6: 비교적 새 이모지(🤖 🙂 🧪 🦀 🟢 🟡 등)가 빈 네모로 나옴",
  ],
  workspace: [
    "workspace-1: ⌘B로 사이드바를 접고 앱을 다시 켜면 프로젝트 레일이 사라지고 되살릴 방법이 없음",
    "workspace-2: 나란히 놓은 화면에서 팔레트나 메뉴를 마우스로 누르면 뒤에 있는 다른 프로젝트로 초점이 넘어감",
    "workspace-3: 폴더가 없어진 프로젝트에서 파일 탭을 닫을 수 없고, 저장하지 않은 초안도 볼 수 없음",
    "workspace-4: 프로젝트를 열거나 닫아도 최근 항목이 갱신되지 않을 때가 많음",
    "workspace-5: 두 번 누르기가 0.3초보다 느리거나 다른 곳을 누른 직후이면 무시됨",
  ],
  settings: [
    "settings-1: 설정 탭이 보이는 동안 마우스로 연 입력 칸(검색 패널 검색어, 탐색기 새 파일 이름)이 포커스를 받지 못해 글자가 들어가지 않음",
    "settings-2: 단축키 편집기의 행이 목록 폭을 채우지 않고 내용 폭으로 줄어들어 단축키·출처·단추 자리가 행마다 다름",
    "settings-3: 언어를 일본어로 바꾸면 UI의 가나·한자가 같은 줄의 라틴 글자보다 약 3px 위에 그려짐",
    "settings-4: Welcome 탭에서 터미널·편집기 탭으로 돌아오면 키보드 포커스가 가지 않아 입력이 버려짐",
    'settings-6: settings.json·AI 프롬프트·새 파일 탭 위에 "활성 파일 없음" 줄이 나옴',
    "settings-7: 영어 UI의 좁은 편집 영역에서 설정 카드가 왼쪽으로 넓어져 목차를 덮음",
  ],
  preview: [
    "preview-1: 마크다운 미리보기가 HTML의 align 속성을 무시해 README의 가운데·오른쪽 정렬이 모두 왼쪽으로 나옴",
    "preview-2: 마크다운 미리보기의 모든 코드 블록 아래에 빈 줄이 하나 더 그려짐",
    "preview-4: BOM 없는 UTF-8 CSV를 미리보기로 열면 한글·일본어가 깨짐(원본도 같아 결정이 필요함)",
    "preview-6: BOM으로 시작하는 파일의 첫 줄에 보이지 않는 글자가 남아 제목 색이 빠지고 열 번호가 하나 밀림",
    "preview-10: 마크다운 미리보기의 링크 밑줄이 글자에서 떨어져 줄 상자 아래 끝에 그려짐",
  ],
  languages3: [
    "language3-1: 일본어 화면에서 일본어 글자가 같은 줄의 영문보다 약 3pt 위로 떠 보임(설정, 탭, 제목 줄, 목록 상자, 입력 안내 글, Git 그래프, 검색 결과 수)",
    "language3-2: 키 바인딩 편집기의 행이 전체 폭을 쓰지 않고 내용 길이만큼 줄어, 단축키·출처·변경 단추가 행마다 다른 자리에 있음",
    "language3-3: 창이 좁으면 설정 화면의 아래쪽 카드가 모두 창 밖으로 넘쳐 스위치와 단추가 잘리고 누를 수 없음",
    'language3-5: 새 파일(Untitled), settings.json, AI 프롬프트 탭 위에 "활성 파일 없음" 띠가 나옴',
  ],
};

const auditArea = (key) =>
  agent(
    BACKGROUND(key) +
      "\n# 맡은 영역(" +
      key +
      ")\n" +
      AREAS[key] +
      "\n\n# 다시 확인할 결함\n- " +
      CHECKS[key].join("\n- ") +
      "\n" +
      METHOD.replace("$FOLDER", () => folder(key)) +
      '\nfinding id 는 "' +
      key +
      '-1" 처럼 영역 키와 번호로 적습니다. 심한 것부터 적습니다.',
    {
      label: "recheck:" + key,
      phase: "Recheck",
      schema: AUDIT_SCHEMA,
      model: "opus",
      effort: "xhigh",
    },
  );

const verifyArea = async (audit, key) => {
  if (!audit) return { key, audit: null, verdicts: [] };
  if (audit.findings.length === 0) return { key, audit, verdicts: [] };
  const verified = await agent(
    BACKGROUND(key) +
      "\n# 할 일: 다른 점검자가 찾은 결함을 반증해 보기\n" +
      "아래 결함마다 시나리오를 직접 다시 돌리고(파일 이름은 verify- 로 시작하게 새로 만듦), 원본 코드의 근거 줄을 직접 열어 봅니다. 재현되지 않거나 원본도 같은 동작이면 refuted, 앞선 점검 기록에 이미 있거나 원본과 다르게 두기로 정한 것이면 duplicate(어느 것인지 duplicateOf 에 적음), 도구의 한계로 확인할 수 없으면 unverified 입니다. 심각도가 과하거나 낮으면 severity 를 고쳐 적습니다. 결함마다 판정을 빠짐없이 냅니다. duplicateOf 가 없으면 빈 문자열로 둡니다.\n" +
      JSON.stringify(audit.findings),
    {
      label: "confirm:" + key,
      phase: "Confirm",
      schema: VERIFY_SCHEMA,
      model: "sonnet",
      effort: "xhigh",
    },
  );
  return { key, audit, verdicts: verified ? verified.verdicts : [] };
};

const MARKER = PARITY + "/wave4/go-verify";
const WAIT_SCHEMA = {
  type: "object",
  properties: { state: { type: "string", enum: ["go", "stop"] } },
  required: ["state"],
};
const signal = await agent(
  "파일이 생기기를 기다리는 일만 합니다. 다른 파일을 읽거나 고치지 않고 다른 명령을 실행하지 않습니다.\n" +
    "다음 명령을 제한 시간 600000ms 로 실행합니다: bash " +
    ROOT +
    "/docs/utils/2026-12-23-wait-for-marker.sh " +
    MARKER +
    "\n" +
    "출력이 waiting 이면 같은 명령을 다시 실행합니다. 몇 번이든 되풀이합니다. 출력이 go 또는 stop 이면 그 값을 state 로 답합니다.",
  {
    label: "wait:verify",
    phase: "Wait",
    schema: WAIT_SCHEMA,
    model: "sonnet",
    effort: "low",
  },
);
if (!signal || signal.state !== "go") return { skipped: true };

const results = await pipeline(Object.keys(AREAS), auditArea, verifyArea);
const done = results.filter(Boolean);
const missing = Object.keys(AREAS).filter(
  (key) => !done.some((r) => r.key === key && r.audit),
);
if (missing.length > 0) log("끝내지 못한 영역: " + missing.join(", "));
return { missing, results: done };
