# 2026-12-14 수정 lane 이어가기 세션의 사용자 지시와 답

## 1. 지시 원문

세션 첫 메시지(문서 위치 목록과 함께):

> "시작해봐 subagent 사용금지 너는 orchestrator, workflow로 opus, sonnet을 적절하게 사용하여 구현"

함께 붙인 문서 위치: `docs/HANDOFF.md`(현재 상태와 다음 할 일), `docs/PROCESS.md`(진행 기록), `docs/acknowledge/2026-12-13-native-review-session-instructions.md`(지시와 답 원문), `docs/quality-assurance/2026-12-13-native-cheap-model-range-review.md`(검토 결과), `docs/utils/2026-12-13-native-fix-lanes/plan.json`(수정 계획).

적용(메인 해석):

- `docs/HANDOFF.md` 8절의 TODO를 위에서부터 진행합니다. 2026-12-13의 중단 지시("이번회차 돌아가는거만 끝나면 멈추고")는 이 지시로 풀렸습니다.
- 메인은 분해, 지시문, 검수, 병합, 게이트, 푸시, 문서만 합니다. 구현·수정·리뷰는 Workflow 도구의 작업자가 하고 Agent 도구(서브에이전트)는 쓰지 않습니다.
- 모델 배분: 구현·수정 opus·xhigh, 리뷰 sonnet·xhigh(lane 실행 script `docs/utils/2026-11-09-native-lane-workflow.js`가 지정). 이번 지시에는 fable이 없으므로 작업자에 fable을 쓰지 않습니다. 동시 작업자 4개 상한은 유지합니다.
- CI에서 흔들리는 앱 검사의 원인 진단과 수정(8절 1번)도 메인이 직접 하지 않고 lane(`fix-desktop-flaky`)으로 돌립니다.

## 2. 선택형 질문의 답

| 질문 | 답 |
| --- | --- |
| "CI에서 흔들린 앱 검사 7건의 panic 메시지는 GitHub Actions artifact `native-gate-logs`에만 있습니다. 실패한 CI 3회(run 49094642719, 49108592271, 49112956437)의 artifact를 `gh run download`로 저장소 밖 로그 폴더에 내려받아 진단 lane(`fix-desktop-flaky`) 지시문에 넣을까요?" | "내려받기 (Recommended)". 적용: `/Users/hyunseokbyun/development/TAIDE-lanes/logs/ci-artifacts-1214/run-<run id>/`에 받았고 실패 지점과 메시지를 `fix-desktop-flaky.json`에 넣음 |
| "원격(브라우저) 터미널에서 프로그램이 동기화 출력(DEC 2026)을 쓰면 wasm에서 `std::time::Instant::now()`가 panic할 수 있습니다(소스 판독, 실행 미확인). 어떻게 고칠까요?" | "지금은 두기". 뒤의 원격 삭제 결정으로 해당 없음 |
| "원격 터미널에 포커스가 있을 때 Ctrl+R·Ctrl+L·Ctrl+D 같은 키가 PTY로 가면서 브라우저 기본 동작(새로고침 등)도 함께 일어납니다. 막으려면 vendored eframe fork(`native/vendor/eframe/src/web/events.rs`의 keydown)에 앱 훅을 넣어야 합니다. fork 수정을 허용할까요?" | "1번이긴한데 직접 구현가능하면 직접구현하고 안되면 1번". 뒤의 원격 삭제 결정으로 해당 없음 |
| "2026-12-04에 저가 모델이 만든 미병합 커밋 `0a16ae36`(원격 HWP 미리보기 요약·분류, 파서를 UI crate로 이동, rhwp 의존 추가)이 `lane/rw-preview`에 남아 있고 현재 HEAD보다 205커밋 뒤처져 있습니다. 어떻게 할까요?" | "새 lane에서 다시 적용 (Recommended)". 뒤의 원격 삭제 결정으로 해당 없음(원격 미리보기 기능이므로) |

이어서 받은 답 네 개(원격 에이전트 diff, 원격 상태바 IDE, 실행 중 lane 정지, 폐기 범위)는 원격 전체 삭제 결정이고 `docs/acknowledge/2026-12-14-native-remote-removal.md`에 질문 문장과 답을 그대로 적었습니다.

## 3. 원격 삭제 결정 뒤의 진행 (메인)

- 3차 lane 3개를 정지하고 회수했습니다(세 worktree 모두 변경 없음).
- 동시 lane 3개로 다시 시작합니다: `fix-desktop-flaky`(CI에서 흔들린 앱 검사 7건), `rw-removal`(native 원격 삭제), `fix-desktop-3`(데스크톱 쪽 남은 항목). 모두 구현·수정 opus·xhigh, 리뷰 sonnet·xhigh입니다.

## 4. 같은 날 뒤의 지시 (병합된 빌드를 사용자가 직접 본 뒤)

메인이 화면과 메모리 확인용으로 병합된 개발 빌드를 격리 데이터로 띄워 두었고, 사용자가 그 창을 직접 써 보며 세 가지를 알려 주었습니다.

> "계속해"

> "Welcome 페이지도 좀 잘 해놔 [Image #3] 중앙에없고 맨위에 붙어있잖아"

> "그리고 html파일 클릭하니 code view가아니라 바로 rendering되어서 웹페이지가 보이더라 이런것도 파일 열기전에 파일우클릭해서 codeview냐 redering view나 하는것도 좀 해놔야지 (기본으로는 codeivew가되어야지 IDE인데)"

> "그리고 에디터에서는 커서가 텍스트 입력할때처럼의 I자형태여야지 그냥 냅다 커서네"

적용(메인 해석):

- user-5 Welcome 화면: 원본은 폭 384px 의 열을 영역의 가로·세로 가운데에 둡니다(`src/features/welcome/welcome-screen.tsx` 47~48행). native 는 왼쪽 위에 그립니다. lane `fix-desktop-6`의 welcome 묶음.
- user-6 기본 열기: 우클릭의 열기 방식 선택은 원본과 native 에 이미 있고, 기본을 코드 편집기로 바꾸는 것은 원본과 다른 사용자 결정입니다. 선택형 답은 "텍스트 형식 모두"(html·htm·svg·csv). 결정 문서 `docs/acknowledge/2026-12-14-native-text-preview-default-editor.md`, lane `fix-desktop-7`.
- user-7 편집기 마우스 커서: 편집기 글자 영역 위에서 I자 커서가 아니라 화살표입니다(native UI·앱 crate 에 `CursorIcon::Text`를 쓰는 곳이 없음). 원본 Monaco 의 영역별 커서를 확인해 같게 합니다. lane `fix-desktop-6`의 cursor 묶음.

## 5. 사용 한도 뒤의 재개 (2026-12-15)

2026-12-15 00:58경 사용 한도에 걸려 멈췄고 10:01에 풀렸습니다. 그때 들어온 사용자 메시지입니다.

> "시작은 오후 7시부터"

뜻이 두 가지로 읽혀(19시에 시작하라는 지시인지, 다른 말인지) 선택형으로 물었습니다.

| 질문 | 답 |
| --- | --- |
| "\"시작은 오후 7시부터\"를 어떻게 적용할까요? 어젯밤 00:58경 사용 한도에 걸려 멈췄던 lane 2개(`fix-desktop-4`, `fix-desktop-8`)가 한도가 풀리면서 10:01에 자동으로 다시 돌기 시작했습니다(지금 10시)." | "지금 계속 진행"(2026-12-15 18:52경에 답함). 적용: 자동으로 다시 시작된 lane 2개를 그대로 두었고, 끝난 뒤 병합·게이트·푸시를 이어서 함 |

| "앱의 `native/taide-native-app/Cargo.toml`에서 쓰지 않게 된 `taide-font` 의존 한 줄을 지우고 `Cargo.lock`을 갱신해도 될까요? 지금은 cargo 경고 1건으로 남아 있고 게이트 통과에는 영향이 없습니다."(2026-12-15 에 세 번 물음) | "쓰지않는 font삭제"(2026-12-15 20:40경). 적용: 앱 `Cargo.toml`의 `taide-font` 한 줄과 `Cargo.lock`의 그 패키지 항목만 삭제. `crates/taide-font`는 Tauri 앱이 쓰므로 그대로 둠 |

## 6. 2026-12-15 저녁의 지시

> "쓰지않는 font삭제"

> "이제 얼마남았어 ?"

> "[Image #4] 이런 자잘한 button align 문제도 좀 잘 해결해두고"

적용(메인 해석):

- 의존 삭제는 5절 표에 적었습니다.
- 소요 시간 질문은 정보 요청이므로 단계별 표로 답하고 실행 중인 것은 그대로 두었습니다.
- user-8 버튼 정렬: 사용자가 붙인 캡처(보관 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/shots-1214/user-report-button-align.png`)는 Welcome 화면이고, 버튼 세 개 안의 아이콘과 글자가 버튼 세로 가운데보다 위에 있습니다(메인이 같은 빌드의 창 캡처에서 잰 값은 버튼 높이 약 36에 글자 중심이 약 8px 위). "이런 자잘한"은 이 한 곳이 아니라 같은 종류를 가리키는 것으로 해석해, Welcome 버튼을 고치고 UI 전체의 버튼을 접근성 노드 트리로 훑어 같은 어긋남을 찾아 고치는 lane `fix-desktop-13`을 돌립니다.

> "그리고 프로젝트 | 프로젝트일떄 | 에 갖다대면 <|> 커서가나와야하는데 여기선 안나오고"

- user-9 분할선 커서: 프로젝트(셸 slot) 두 개를 나란히 둔 화면의 분할선에 올리면 원본은 `cursor-col-resize`(`src/features/split/pane-separator.tsx` 18행)인데 native 는 커서를 내지 않습니다(`shell.rs`에서 크기 조절 커서를 내는 곳은 사이드바와 Problems 분리선뿐). pane 분할선도 같습니다. lane `fix-desktop-13`의 dividers 묶음에서 고치고 크기 조절 손잡이 전체를 원본과 대조합니다.

> "그리고 이미 배치된 프로젝트창의 프로젝트이름을 드래그하면 다시 위치조정이 가능해야하는데 그것도안되고"

> "[Image #5] 그리고 이런게 계쏙나오네 align 제대로 안맞춰 ?"

> "그리고 editor에서 우클릭하면 나오는 context메뉴가 제자리에서 우클릭하면 켜지자마자 바로 꺼지고 키자마자 바로 움직여야 context menu가 안꺼지고 켜져있는 버그가있어"

> "방금 버그는 에디터의 빈부분을 우클릭했을떄야"

- user-10 헤더 끌기: 원본은 slot 헤더를 끌 수 없고 rail 아이콘을 끌어 놓는 방식입니다. 선택형으로 물었고 답은 "헤더 끌기 추가". 결정 문서 `docs/acknowledge/2026-12-15-native-slot-header-drag.md`, lane `fix-desktop-14`의 slot-drag 묶음(같은 lane 의 dividers 묶음이 user-9).
- user-11 안내 화면 정렬: 캡처(Image #5)는 바이너리 파일을 연 탭이고 "This file cannot be opened in the editor" 안내가 영역 위쪽에 붙어 있습니다. 원본은 `editor-pane.tsx` 398~411행에서 가로·세로 가운데입니다. "계속 나온다"는 지적이므로 원본에서 가운데에 놓는 화면을 전부 찾아 대조합니다. lane `fix-desktop-13`(묶음 buttons 가 user-8, empty-states 가 user-11).
- user-12 편집기 우클릭 메뉴: 편집기의 빈 부분을 제자리에서 우클릭하면 메뉴가 열리자마자 닫힘. lane `fix-desktop-12`의 첫 묶음 context-menu.

> "[Image #6] 그리고 아이콘 없애려면 다 없애던가 애매하게 몇개만 넣는건 대체 무슨보버이야 일관성을 위해 그냥 다 없애는것도 나빠보이지않아"

> "[Image #7] 얘는 왜 검은색 아이콘이고"

> "[Image #8] AI provider는 왜 ollama cloud, codex밖에없지 ? anthrophic 이랑 gemini도 넣어"

- user-13 메뉴 아이콘: 원본도 일부 항목에만 아이콘이 있습니다. 선택형 답은 "모든 메뉴에서 제거". 결정 문서 `docs/acknowledge/2026-12-15-native-menu-icons-removed.md`, lane `fix-desktop-12`의 context-menu 묶음.
- user-14 버튼 아이콘 색: 설정 Plugins 의 Open Plugins Folder 버튼 아이콘이 검은색. lane `fix-desktop-13`의 buttons 묶음(버튼 훑기 검사에 아이콘 색 추가).
- user-15 AI provider 추가: Anthropic 과 Gemini 를 더하라는 지시. 원본에 없는 새 기능이고 Tauri 와 함께 쓰는 공용 crate 에 닿을 수 있어, 기존 provider 구조와 두 API 의 공식 문서를 확인해 지시문을 쓴 뒤 lane 자리가 나면 돌립니다(동시 4개 상한). 확인 결과와 메인이 정한 범위·API 선택은 `docs/acknowledge/2026-12-15-native-ai-providers-anthropic-gemini.md`, 지시문은 `docs/utils/2026-12-13-native-fix-lanes/ai-providers.json`입니다.

> "keyboard shortcut에 command + o 누르면 open 창이 나와야하는데 그것도없고 shortcut도 다 확인해서 수정 및 고도화해두고"

- user-16 단축키: 원본 키맵(`src/shared/lib/keymap/keymap.ts`의 APP_KEYMAP)과 Tauri 메뉴에는 Cmd+O 가 없습니다. 메인 해석: (1) 정의된 단축키가 실제 앱에서 모두 동작하는지 전수 확인하고 고침, (2) Cmd+O 로 폴더 열기(새 단축키, 기존 명령 사용), (3) "고도화"는 이미 있는 명령인데 키가 없는 것에 VS Code·macOS 표준 키를 붙이는 것으로 한정(겹치지 않고 문구가 이미 있을 때만, 나머지는 후보 표로 남겨 사용자에게 보여 줌). lane `fix-desktop-15`(묶음 audit·additions).
- 동시 lane 상한(4개) 때문에 이번 차수는 사용자 보고 건을 다루는 `fix-desktop-12`·`13`·`14`·`15`를 먼저 돌리고, 흔들리는 검사 4차(`fix-desktop-11`)와 AI provider 추가(user-15)는 자리가 나면 돌립니다.

## 7. 2026-12-15 사용자 보고 lane 결과에서 메인이 정한 후속

사용자 보고 lane 4개(`fix-desktop-12`·`13`·`14`·`15`)가 끝난 뒤, 남은 항목 가운데 사용자에게 묻지 않고 메인이 정한 것입니다. 근거는 사용자가 같은 종류의 어긋남 전체가 맞기를 요구했다는 점("이런 자잘한 button align 문제도 좀 잘 해결해두고", "이런게 계속 나오네 align 제대로 안맞춰?", "일관성")과 원본 재현 기준입니다. 바꾸고 싶은 항목이 있으면 그 항목만 알려 주시면 됩니다.

| 항목 | 메인 결정 | lane |
| --- | --- | --- |
| 헤더를 자기 slot 가장자리에 놓음 | 지금은 "이미 다른 슬롯에 열려 있는 프로젝트입니다" 오류가 뜸 → 바뀌는 것이 없는 놓기이므로 무동작 | `fix-desktop-16` slot-drag |
| 분할선을 누를 때의 초점 | 원본처럼 누를 때 초점을 줌 | `fix-desktop-16` slot-drag |
| 우클릭 메뉴를 여는 시점 | macOS 에서는 모든 메뉴가 누를 때 열림(지금은 편집기·터미널만 누를 때, 탐색기·탭·rail·Git 은 놓을 때). 다른 OS 는 지금 동작 유지 | `fix-desktop-16` menus |
| 메뉴 밖 닫기와 다시 열기 | 원본처럼 밖을 누를 때 닫고, 다른 자리를 우클릭하면 그 자리에 다시 엶 | `fix-desktop-16` menus |
| 쓰이지 않게 된 메뉴 아이콘 자산 | Lucide variant 와 SVG 를 지움(지금 코드에서 쓰이지 않음을 다시 확인한 것만) | `fix-desktop-16` menus |
| 기본 스크롤 막대의 남은 적용처 | 원본에서 기본 막대가 나오는 곳에는 모두 적용(마크다운 코드 블록, 시트 탭 줄, breadcrumbs, textarea) | `fix-desktop-17` scrollbars |
| 버튼 훑기·가운데 안내 화면의 남은 화면 | 앞 lane 이 닿지 못한 화면을 같은 검사로 훑고 고침 | `fix-desktop-17` button-sweep, centered-states |

사용자에게 물을 것으로 남긴 것(묻지 않고 진행하지 않음):

- 단축키 후보 가운데 새 명령이 필요한 것: ⌘N 새 파일, ⇧⌘N 새 창, ⇧⌘S 다른 이름으로 저장, ⌥⌘S 모두 저장, 탭 고정, ⇧⌘W 창 닫기, ⌃⌘F 전체 화면, ⌥Z 줄 바꿈, ⇧⌘M 문제 보기, ⌘J 패널, ⌃-·⌃⇧- 뒤로·앞으로(`docs/quality-assurance/2026-12-15-native-lane-fix-desktop-15-additions.md` 4.2절). 2026-12-15 응답에서 표로 보여 주었습니다.
- 한글 조합 중 ⌘키가 앱에 오지 않는 것이 실기에서 확인되면 winit vendor patch 가 필요합니다(Cargo 변경, 허락 항목).
- 헤더 끌기 이동을 원자적으로 만들려면 Tauri 와 함께 쓰는 서버 명령을 새로 둬야 합니다. 지금은 닫은 뒤 놓는 두 단계입니다.

## 8. 정지 지시 (2026-12-16 00:24)

> "얼마나 남았어 ?"

- 정보 요청으로 보고 표로 답한 뒤 계속 진행했습니다(lane 4개 완료까지 약 2시간 15분).

> "지금 도는거까지만 하고 멈춰 이제 자야한느데 쿨러소리가 매우 시끄럽네
> 멈추고 새세션용 프롬프트와 문서 다고도화해놓고 새세션에서 정확하게 이어갈수있도록 프롬프트 준비해놔"

- "지금 도는 것까지만"이 실행 중인 lane 을 끝까지 두라는 뜻인지(약 1시간 30분 더 팬 소음) 지금 멈추라는 뜻인지에 따라 결과가 달라 선택형으로 물었습니다.

| 질문 | 답 |
| --- | --- |
| "지금 lane 4개(fix-desktop-11·16·17·18)가 빌드와 검사를 돌리고 있어 팬이 계속 돕니다. 끝까지 두면 약 1시간 30분 더 걸리고, 지금 멈추면 1~2분 안에 조용해집니다(진행분은 각 worktree 에 남아 새 세션에서 이어받음, 멈춘 단계는 다시 실행). 어떻게 할까요?" | "지금 멈춤 (Recommended)": lane 4개를 지금 정지. 돌고 있는 게이트(약 5분)만 끝내 AI provider 병합분을 푸시하고, 인계 문서와 새 세션 프롬프트를 써 둠. 새 세션에서 lane 을 이어서 실행 |

- 적용: lane 4개를 정지했고(빌드·검사 프로세스가 남지 않았음을 확인), worktree·브랜치·target 은 그대로 두었습니다. 정지 시점의 상태는 `docs/HANDOFF.md` 3.2절과 각 lane 지시문의 "다시 시작할 때" 절에 있습니다. 새 세션 프롬프트는 `docs/handoff/native-completion/90-new-session-prompt.md` 입니다.
- 다음에 같은 상황이면: 사용자가 자러 간다거나 소음을 말하면 실행 중인 lane 을 지금 멈출지 바로 선택형으로 묻습니다. 새 세션에서 정지된 lane 을 다시 시작할 때도 동시에 몇 개를 돌릴지 먼저 묻습니다.

## 9. 새 세션 시작 (2026-12-16 저녁)

사용자가 새 세션의 첫 메시지로 `docs/handoff/native-completion/90-new-session-prompt.md` 를 가리켰습니다. 그 프롬프트대로 상태를 확인한 뒤(문서와 같음) 선택형으로 네 가지를 한 번에 물었습니다(2026-12-16 19:00경).

| 질문 | 답 |
| --- | --- |
| "정지된 lane 4개(fix-desktop-18·16·17·11)를 다시 시작합니다. 빌드와 검사가 돌아 팬 소음이 납니다. 동시에 몇 개를 돌릴까요? (어제 관측: 3~4개 동시일 때 lane 하나가 64~125분)" | "18 먼저, 이어서 3개 (Recommended)": fix-desktop-18 만 먼저 돌려 병합·게이트·푸시로 CI 를 되살린 뒤 16·17·11 을 함께 돌림 |
| "새 명령을 만들어야 해서 넣지 않은 단축키 후보 가운데 무엇을 넣을까요? 원본에 없는 기능이라 고르신 묶음만 lane 으로 넣습니다(여러 개 선택 가능)." | 세 묶음 모두: "보기 전환 3개 (Recommended)"(⌥Z 줄 바꿈 토글, ⇧⌘M 문제 보기, ⌘J 패널 토글), "파일 3개"(⌘N 새 파일, ⇧⌘S 다른 이름으로 저장, ⌥⌘S 모두 저장), "창·탭·이동 5개"(⇧⌘N 새 창, ⇧⌘W 창 닫기, ⌃⌘F 전체 화면, 탭 고정, ⌃-·⌃⇧- 뒤로·앞으로) |
| "어제 띄워 둔 빌드(AI provider 포함)에서 직접 확인이 끝난 것을 모두 골라 주세요. 문제가 있던 항목은 '기타'에 적어 주시면 됩니다. 확인용 앱은 지금 꺼져 있어 같은 빌드로 다시 띄워 둡니다." | (직접 입력) "다 테스트는안해봤지만 거의다 정상인데 divider 드래그했다가 놓으면 색이 원래대로 안돌아왔다가 다시 드래그해야 원래대로 돌아가" |
| "AI provider 구현에서 메인이 하지 않기로 정한 두 가지를 바꿀까요? (여러 개 선택 가능)" | "그대로 둠 (Recommended)": Anthropic 의 서버 쪽 거절 fallback 을 켜지 않고 Gemini 는 `generateContent` 를 유지 |

적용(메인 해석):

- 동시 lane: `fix-desktop-18` 하나를 먼저 실행하고, 병합·게이트·푸시가 끝나면 `fix-desktop-16`·`17`·`11` 을 함께 실행합니다. 동시 실행은 세 개를 넘기지 않습니다(사용자가 고른 수).
- 단축키: 후보 11개를 모두 넣습니다. 원본에 없는 새 명령이므로 "원본과 다름"으로 기록하고 새 lane(`fix-desktop-19`)으로 구현합니다. 키·명령 등록부가 `fix-desktop-16` 의 cursors-keys 묶음과 겹치고 동시 실행 수를 셋으로 지키기 위해 `fix-desktop-16` 을 병합한 뒤에 실행합니다. 키가 겹치는 두 곳(⌘N·⇧⌘N 은 탐색기 포커스에서 새 파일·새 폴더)은 질문의 선택지에 적은 대로 탐색기 포커스에서는 지금 동작을 유지합니다. 그 밖의 설계(다른 이름으로 저장의 대화상자, 새 창의 내용, 뒤로·앞으로의 위치 이력 범위)는 메인이 VS Code 의 같은 명령과 원본 TS 의 관련 코드를 근거로 정해 지시문과 결정 문서에 적습니다.
- 실기: "거의 다 정상"은 항목별 확인이 아니므로 기능표 판정과 6절 8번의 실기 항목은 그대로 둡니다(전부 확인했다는 답이 아님). 한글 조합 중 단축키와 AI provider 실제 키는 답에 없어 미확인(실기)로 남깁니다.
- user-17 분할선 색(새 보고): 분할선을 끌었다 놓으면 색이 기본으로 돌아오지 않고, 다시 끌어야 돌아옵니다. 2026-12-15 의 `fix-desktop-14`(분할선 hover 색·누름 우선)가 넣은 상태가 놓을 때 풀리지 않는 것으로 추정합니다(미확인). `fix-desktop-16` 의 slot-drag 묶음(분할선 누를 때 초점)이 같은 코드를 고치므로 그 묶음에 항목 `sd16-divider-release-color` 로 더하고, 같은 종류의 손잡이(slot·pane·Markdown 분할선, 사이드바·Problems·Git 그래프 분리선, diff sash)를 전부 같은 검사로 확인하게 합니다.
- AI provider: 바꾸지 않습니다. HANDOFF 6절 9번을 닫습니다.

## 10. 2026-12-16 저녁 lane 결과에서 메인이 정한 것

`fix-desktop-16`·`17`·`18` 이 올린 결정 요청과 남긴 항목 가운데 사용자에게 묻지 않고 메인이 정한 것입니다. 근거는 원본 재현 기준과 사용자가 요구한 "같은 종류 전체"입니다. 바꾸고 싶은 항목이 있으면 그 항목만 알려 주시면 됩니다.

| 항목 | 메인 결정 | 근거 |
| --- | --- | --- |
| 분할선의 hover 색 범위(user-17 의 원인) | 선 상자(두께 설정값, 기본 1px) 위에 포인터가 있거나 끄는 중일 때만 강조색. 양옆 8px 누름 영역에서는 커서만 바뀜. `fix-desktop-14` 가 정한 "8px 영역 전체를 칠함"을 되돌림 | 원본 `pane-separator.tsx` 18행 `hover:bg-ring` 은 선 요소 자신의 hover 에서만 색이 바뀜. 8px 를 칠하면 끌었다 놓은 뒤 포인터가 선 근처에 남아 색이 돌아오지 않는 것처럼 보임(`docs/bug/2026-12-16-native-divider-release-color.md`) |
| 놓은 뒤 분할선 위치 | host 응답이 오기 전에도 놓은 자리에 그대로 둠 | 원본 패널 그룹은 배치를 직접 들고 있어 놓은 자리에서 되돌아가지 않음 |
| 편집기 고정 줄(sticky scroll)의 우클릭 메뉴 | 다른 메뉴와 같은 공용 경로로 옮김(macOS 에서 누를 때 열림, 밖 누름에 닫힘) | 2026-12-15 의 "메뉴 여는 시점 통일" 결정에서 빠져 있던 메뉴. 리뷰가 찾음 |
| rail 오류 fallback 글의 넘침 | "넘침 없음"이 아니라 "단어 가운데에서 끊지 않음, 한글·한자·가나는 글자 단위로 감음"으로 단언. rail 보다 넓은 라틴 단어 하나와 한 줄 버튼은 원본처럼 넘침 | 원본 `error-boundary.tsx` 68행과 `button.tsx` 8행(`whitespace-nowrap`). 넘치지 않게 하면 원본과 달라짐 |
| 한쪽 방향 크기 조절 커서 | 참조 peek 의 분할선에만 둠. 높이 조절·찾기·완성·hover 문서·diff sash 는 그대로 | Monaco 에서 한계 상태가 있는 것은 `SplitView` 뿐이고 그것을 쓰는 곳이 참조 peek 과 표 위젯뿐임(리뷰가 원본 소스로 확인) |
| Git 그래프 분리선의 키보드 크기 조절과 누름 초점 | 다음 lane 후보로 넣음(원본에 있는 동작이 native 에 없음) | 원본은 다른 분리선과 같은 `PaneSeparator`. 원본 기능의 빈칸이라 사용자 결정이 아니라 구현 대상 |

사용자 확인으로 남는 것:

- 분할선을 끌었다 놓은 뒤 색이 돌아오는지(user-17). 자동 검사로는 "놓은 뒤 포인터가 선 근처에 있으면 색이 남는다"까지만 재현했고, "다시 끌어야 돌아온다"는 그대로 재현하지 못했습니다. 새 빌드에서도 색이 남으면 어떤 조작이었는지 알려 주시면 그 경로(창 가장자리 밖에서 놓기 등)를 따로 진단합니다.
- 헤더 끌기 이동이 "닫은 뒤 놓기" 두 단계인 점과 오래된 요청의 영어 문구(2026-12-15 부터 열려 있음, 7절).

## 11. 2026-12-16 밤의 질문과 지시

> (22:55경) "얼마나 남았어 ?"

- 정보 요청으로 보고 단계별 예상 시각 표로 답했고 실행 중인 lane 은 그대로 두었습니다.

> (22:57경) "그리고 무슨 CI 가 36분이나 걸리는데 어떻게 최적화는못하는거야 ?"

> "githuc action의 cache도이용할수잇으면 이요하고 뭐 여러가지 기법 많을듯한데"

- CI 로그를 단계별로 재서 원인과 방법을 보여 주고 선택형으로 물었습니다. 답은 "A+B (Recommended)"이고, 이어진 문장에 따라 캐시(C)도 함께 켰습니다. 질문과 답 원문, 측정, 바꾼 것, 검토하고 하지 않은 기법은 `docs/acknowledge/2026-12-16-ci-native-job-split-and-cache.md` 입니다.
