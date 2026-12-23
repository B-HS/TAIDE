export const meta = {
  name: "native-function-audit",
  description:
    "정식 출시 전 기능 점검: 영역마다 창 없는 드라이버로 실제 앱을 눌러 보고 원본 동작과 비교한 뒤 다른 작업자가 재현(제품 코드 읽기 전용)",
  phases: [
    { title: "Audit", detail: "영역별로 눌러 보고 원본과 비교", model: "opus" },
    { title: "Verify", detail: "찾은 결함을 다시 재현하고 중복 제거", model: "sonnet" },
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

const folder = (key) => PARITY + "/lanes/audit-" + key;

const BACKGROUND = (key) => `
당신은 TAIDE(macOS 데스크톱 IDE)의 출시 전 기능 점검자입니다. 한국어 존댓말, 이모지 금지.

# 배경
TAIDE 는 Tauri + React 앱(원본, v0.3.0)을 Rust(egui)로 옮긴 native 앱입니다. 곧 정식 출시합니다. 단위 검사는 모두 통과하지만, 메인이 실제로 눌러 보니 정의로 이동이 안 되고 터미널 끌기 선택이 안 되는 결함이 나왔습니다. 검사가 가짜 서버나 함수 직접 호출만 써서 놓친 것입니다. 같은 종류의 결함을 출시 전에 찾는 것이 목적입니다.
- native 코드: ${ROOT}/native/taide-native-{app,ui,editor,syntax,terminal}, 공용 ${ROOT}/crates. 원본 코드: ${OLD}/src(React), ${OLD}/src-tauri.
- 원본이 쓴 라이브러리(Monaco, xterm 등)의 소스: ${ROOT}/node_modules
- 앞선 점검 결과: ${QA}/2026-12-23-native-driver-smoke.md(먼저 읽음. 1절의 결함은 다시 적지 않고, 2절의 정상 항목은 다른 조건에서만 다시 봄)

# 도구
창 없는 드라이버가 실제 앱을 돌립니다. 사용법은 ${DRIVER_DOCS}/README.md, 시나리오 예시는 ${DRIVER_DOCS}/scenarios 와 ${PARITY}/lanes/self-test/scenarios 에 있습니다. 실행 파일은 이미 빌드돼 있습니다. cargo 를 실행하지 않습니다.
- 실행: bash ${DRIVER_DOCS}/shot.sh ${PARITY} audit-${key} ${DRIVER_TARGET} ${folder(key)}/scenarios/<이름>.json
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
- 도구가 거절한 일을 다른 방법으로 비켜 가지 않습니다. 못 한 것은 notCovered 에 적습니다.

# 결함으로 적지 않는 것
- 2차 lane 이 이미 고치는 것: ${FINDINGS}/fix-desktop-{27,28,30,31,32,33}-*.md. rg 로 같은 증상이 있는지 먼저 찾습니다.
- 이미 정한 원본과의 차이: ${ACK}/2026-12-14-native-text-preview-default-editor.md, 2026-12-15-native-menu-icons-removed.md, 2026-12-15-native-slot-header-drag.md, 2026-12-15-native-ai-providers-anthropic-gemini.md, 2026-12-16-native-shortcut-new-commands.md, 2026-12-14-native-remote-removal.md, 2026-12-01-native-editor-original-defaults.md, 2026-12-14-native-fix-session-instructions.md, 2026-12-22-native-direct-release-without-beta.md
- 1~2px 차이, 색 한두 단계, 글꼴 렌더링 차이. 이번에는 화면 맞춤이 아니라 기능을 봅니다.
- 드라이버의 한계로 생긴 것(창 제목 줄, WKWebView, 네이티브 메뉴, 클립보드). 앱의 결함인지 드라이버 탓인지 코드로 확인합니다.
`;

const METHOD = `
# 방법
1. 이 영역에서 사용자가 하는 일을 원본 코드에서 목록으로 만듭니다(명령, 단축키, 메뉴 항목, 끌기, 입력, 빈 상태, 오류 상태). 단축키는 원본의 기본 키 정의를 봅니다.
2. 시나리오로 하나씩 해 보고 PNG 와 디스크의 결과(파일 내용, git 상태, settings.json, session.json)로 확인합니다. 사람 속도로 입력합니다(드라이버의 기본값).
3. 예상과 다르면 원본 코드의 같은 자리를 읽어 원본 동작을 확정하고, native 코드에서 원인을 찾습니다. 두 번 이상 재현한 것만 적습니다.
4. 한 가지를 확인할 때 정상 경로만 보지 않습니다. 한글과 일본어, 공백과 특수 문자가 든 경로, 빈 입력, 취소(Escape), 빠른 반복, 실행 취소를 함께 봅니다.
5. severity: blocker 는 기능이 안 되거나 데이터를 잃거나 앱이 멈춤. noticeable 은 평소에 쓰면 바로 눈에 띔. minor 는 드문 조건.
6. 해 본 일을 covered 에, 못 본 일을 notCovered 에 빠짐없이 적습니다. 하지 않은 것을 정상이라고 적지 않습니다. 결함이 없으면 없다고 적습니다.
7. 결함을 하나 확인할 때마다 $FOLDER/findings.json 에 적어 둡니다. 중간에 멈춰도 남게 하려는 것입니다.
`;

const FINDING = {
  type: "object",
  properties: {
    id: { type: "string" },
    title: { type: "string" },
    scenario: { type: "string", description: "재현하는 시나리오 파일의 절대 경로. 없으면 빈 문자열" },
    steps: { type: "string" },
    expected: { type: "string", description: "원본 동작과 근거(파일:줄)" },
    actual: { type: "string", description: "native 의 결과와 근거(PNG 경로 또는 파일 내용)" },
    cause: { type: "string", description: "native 의 원인(파일:줄). 모르면 어디까지 봤는지" },
    fix: { type: "string" },
    severity: { type: "string", enum: ["blocker", "noticeable", "minor"] },
    certainty: { type: "string", enum: ["certain", "uncertain"] },
  },
  required: ["id", "title", "scenario", "steps", "expected", "actual", "cause", "fix", "severity", "certainty"],
};
const AUDIT_SCHEMA = {
  type: "object",
  properties: {
    area: { type: "string" },
    covered: { type: "array", items: { type: "string" } },
    notCovered: { type: "array", items: { type: "string" } },
    findings: { type: "array", items: FINDING },
  },
  required: ["area", "covered", "notCovered", "findings"],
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
          verdict: { type: "string", enum: ["confirmed", "refuted", "duplicate", "unverified"] },
          severity: { type: "string", enum: ["blocker", "noticeable", "minor"] },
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
  explorer:
    "탐색기와 파일: 새 파일·새 폴더·이름 바꾸기(대소문자만 바꾸기, 이미 있는 이름, 확장자 바꾸기, 열린 파일의 이름), 끌어서 옮기기와 여러 개 선택, 복제, 숨김 파일과 무시된 파일, 바깥에서 생기고 지워진 파일의 반영, 깊은 폴더와 긴 이름, 심볼릭 링크, 읽기 전용 파일, 키보드로 이동. 삭제는 확인 창이 뜨는 것까지만 봄",
  search:
    "검색과 이동: 프로젝트 검색(대소문자, 단어, 정규식, 포함·제외 glob, 한글, 여러 줄, 결과가 아주 많을 때, 검색 중 취소), 프로젝트 전체 바꾸기와 저장하지 않은 문서, 빠른 열기(경로 조각, 줄 번호 붙이기, 한글 이름), 명령 팔레트의 모든 명령이 실제로 실행되는지, 파일 심볼과 작업 영역 심볼, 아웃라인, 뒤로·앞으로 가기",
  gitChanges:
    "Git 변경 다루기: 스테이지·해제(파일, 폴더, 여러 개, 부분), 변경 버리기의 확인 창, 커밋·수정 커밋, 빈 메시지, 커밋 hook 실패, 이름 바뀐 파일과 지워진 파일, 추적하지 않는 파일, diff 보기(나란히·한 줄로, 큰 파일, 이진 파일, 한글), 편집기의 Git 변경 막대와 blame, git 저장소가 아닌 폴더, 하위 폴더가 저장소인 경우",
  gitBranches:
    "Git 브랜치와 기록: 브랜치 만들기·바꾸기·이름·삭제, 변경이 있을 때 바꾸기, 병합·rebase·cherry-pick 과 충돌 해결 화면, 중단과 계속, 스태시, 태그, 커밋 그래프와 상세, 되돌리기, 로컬 bare 저장소로 fetch·pull·push 와 거절된 push, upstream 없는 브랜치, worktree, detached HEAD",
  editorKeys:
    "편집기 명령과 단축키: 원본이 등록한 편집기 명령과 Monaco 기본 단축키를 모두 하나씩(줄 복제·삭제·이동·합치기, 단어 단위 이동과 삭제, 다중 커서 추가 방법 전부, 상자 선택, 대소문자 바꾸기, 들여쓰기, 접기, 괄호 이동, 주석, 찾기·바꾸기의 정규식과 되돌리기, 선택 확장), snippet 과 Tab, 자동 닫기, 실행 취소의 묶음 단위, 한글·일본어·이모지·결합 문자 위에서의 커서와 삭제",
  editorFiles:
    "문서의 저장과 수명: 저장·모두 저장·다른 이름으로 저장, 자동 저장, 저장 때 정리(끝 공백, 마지막 줄바꿈, 형식 맞추기), CRLF·BOM·UTF-8 이 아닌 파일·이진 파일·10MB 이상 파일·한 줄이 아주 긴 파일, 저장하지 않은 채 닫기, 바깥에서 바뀐 파일과의 충돌, 지워진 파일의 탭, 같은 파일을 두 창에서 열기, 새 파일(untitled), 읽기 전용, 저장 실패",
  language:
    "언어 기능(vtsls, rust-analyzer): 진단 패널과 다음 문제로 이동, 코드 동작과 import 정리, 형식 맞추기(문서·선택), 여러 파일에 걸친 이름 바꾸기, 자동 import 완성, 완성 목록의 정렬과 받아들이는 키, 서명 도움말, 문서 심볼, 계층 보기, 구문 색(여러 언어), 언어 바꾸기, 서버가 죽었을 때, 서버가 없을 때의 안내. 정의로 이동, hover, 띄어쓰기 완성, 타입 힌트는 lane 이 고치는 중",
  terminal:
    "터미널: 여러 개 열기·이름·분할·닫기, 크기를 바꿀 때 줄바꿈, 긴 출력과 되돌려 보기, 터미널 안 검색, 파일 경로와 주소 링크(파일만 열어 봄), Ctrl·Option 조합 키, 화면 전체 프로그램(vim, less, top), 색 256·truecolor, 셸이 끝났을 때, 시작 폴더, 이모지와 한글 폭, 많은 출력 중 입력, 앱을 다시 켰을 때의 복원, 에이전트 감지 표시. 끌기 선택은 lane 이 고치는 중",
  workspace:
    "프로젝트와 창 배치: 여러 프로젝트 열기·바꾸기·순서·닫기, 나란히 놓기, 탭 고정·미리보기 탭·탭 순서·분할과 합치기·크기 조절, 사이드바와 패널 접기, 집중 모드, 앱을 다시 켰을 때 모든 것의 복원, 없어진 프로젝트 폴더, 저장하지 않은 내용이 있을 때의 종료, 작은 창 크기, 환영 화면, 창 크기 변경",
  settings:
    "설정이 실제로 먹는지: 설정 화면의 모든 항목을 하나씩 바꿔 화면과 동작에 반영되는지, settings.json 에 저장되고 다시 켰을 때 유지되는지, 원본 이름과 값 형식이 같은지, 단축키 편집(충돌, 되돌리기, 두 단계 키), snippet 편집, 테마 편집과 가져오기, 언어(ko, en, ja) 전환, 잘못된 값이 든 settings.json",
  preview:
    "미리보기와 파일 종류: Markdown(표, 코드, 작업 목록, 그림, 내부 링크, 수식, mermaid 등 원본이 지원한 것), CSV(따옴표, 큰 파일, 한글), 이미지(png, jpg, gif, webp, svg, 확대와 이동), HWP·HWPX, docx·xlsx·pptx 등 원본이 연 문서, PDF, JSON, 압축 파일, 깨진 파일과 빈 파일, 편집하면 따라 바뀌는 미리보기, 미리보기와 편집기 오가기. HTML·비디오·오디오의 실제 표시는 볼 수 없으니 안내와 오류 경로만 봄",
  language3:
    "화면 문구와 알림: ko·en·ja 세 언어에서 주요 화면과 대화상자, 메뉴, 알림, 오류 문구를 열어 번역 키가 그대로 보이는 곳, 다른 언어가 섞인 곳, 잘리거나 넘친 곳, 자리 표시({name} 같은 것)가 치환되지 않은 곳, 단수·복수와 조사, 툴팁의 단축키 표시가 실제 키와 다른 곳을 찾음. 원본의 문구 파일과 native 문구 파일의 키도 대조",
  migration:
    "이전 데이터와 출시 준비: v0.3.0 이 쓰던 데이터(projects, session.json, settings.json, 테마, snippet, 단축키, 최근 목록 등 원본 코드가 쓰는 모든 파일)를 원본 형식대로 만들어 native 로 열었을 때 이어지는지, native 가 쓴 파일을 원본 코드가 다시 읽을 수 있는지(코드로 대조), 깨진 데이터 파일로 시작하기, 데이터 폴더에 쓸 수 없을 때. 그리고 ${ROOT}/docs/release-notes/v0.5.0.md 의 모든 문장(단축키 표 포함)을 지금 코드와 대조하고, ${ROOT}/.github/workflows/release.yml, ${ROOT}/scripts/package-native.sh, ${ROOT}/docs/deployment.md 를 읽어 태그를 올렸을 때 실패할 곳과 버전을 올릴 때 함께 고칠 파일을 찾음(읽기만 함)",
};

const auditArea = (key) =>
  agent(
    BACKGROUND(key) +
      "\n# 맡은 영역(" + key + ")\n" + AREAS[key] + "\n" +
      METHOD.replace("$FOLDER", () => folder(key)) +
      '\nfinding id 는 "' + key + '-1" 처럼 영역 키와 번호로 적습니다. 심한 것부터 적습니다.',
    { label: "audit:" + key, phase: "Audit", schema: AUDIT_SCHEMA, model: "opus", effort: "xhigh" },
  );

const verifyArea = async (audit, key) => {
  if (!audit) return { key, audit: null, verdicts: [] };
  if (audit.findings.length === 0) return { key, audit, verdicts: [] };
  const verified = await agent(
    BACKGROUND(key) +
      "\n# 할 일: 다른 점검자가 찾은 결함을 반증해 보기\n" +
      "아래 결함마다 시나리오를 직접 다시 돌리고(파일 이름은 verify- 로 시작하게 새로 만듦), 원본 코드의 근거 줄을 직접 열어 봅니다. 재현되지 않거나 원본도 같은 동작이면 refuted, 2차 lane 의 finding 이나 앞선 점검 기록에 이미 있으면 duplicate(어느 것인지 duplicateOf 에 적음), 도구의 한계로 확인할 수 없으면 unverified 입니다. 심각도가 과하거나 낮으면 severity 를 고쳐 적습니다. 결함마다 판정을 빠짐없이 냅니다. duplicateOf 가 없으면 빈 문자열로 둡니다.\n" +
      JSON.stringify(audit.findings),
    { label: "verify:" + key, phase: "Verify", schema: VERIFY_SCHEMA, model: "sonnet", effort: "xhigh" },
  );
  return { key, audit, verdicts: verified ? verified.verdicts : [] };
};

const results = await pipeline(Object.keys(AREAS), auditArea, verifyArea);
const done = results.filter(Boolean);
const missing = Object.keys(AREAS).filter((key) => !done.some((r) => r.key === key && r.audit));
if (missing.length > 0) log("끝내지 못한 영역: " + missing.join(", "));
return { missing, results: done };
