# lane fix-desktop-19 작업자 지시문 전문

> 이 파일은 `bun docs/utils/2026-12-03-native-lane-script.ts docs/utils/2026-12-13-native-fix-lanes/fix-desktop-19.json <out.js> --prompts <이 파일>`이 만든 것입니다. 고치려면 지시문 원본(`docs/utils/2026-12-13-native-fix-lanes/fix-desktop-19.json`)을 고치고 다시 만듭니다.

Workflow 도구가 없는 실행 환경에서도 같은 lane을 그대로 돌릴 수 있게, 작업자에게 주는 지시문을 단계 순서대로 적었습니다. 절차는 `docs/memory/2026-10-28-native-lane-operations.md` 8절입니다.

- 기준 커밋: `a9e6a314`. worktree `/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19`(브랜치 `lane/fix-desktop-19`), cargo target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19`.
- 단계마다 새 작업자 세션 하나를 worktree 에서 실행하고, 아래 지시문 전체를 그대로 줍니다. 구현 묶음은 적힌 순서대로 하나씩 합니다(동시에 돌리지 않음).
- 리뷰 단계 지시문의 "작업자 요약" JSON 과 수정 단계 지시문의 "차단"·"과대 판정"·"비차단" JSON 은 자리표시자입니다. 앞 단계가 실제로 돌려준 값으로 바꿔 넣습니다.
- 수정 단계는 리뷰의 verdict 가 "needs-fix"이거나 statusOverclaims 가 비어 있지 않을 때만 실행합니다.
- 모델: 구현·수정은 가장 강한 코딩 모델을 최고 추론 강도로(이 저장소의 합의는 opus·xhigh), 리뷰는 구현과 다른 모델로(sonnet·xhigh) 실행합니다. 해당 모델이 없는 환경에서는 같은 역할 구분만 지킵니다.
- 반환 형식: 구현·수정 단계는 마지막에 다음 필드를 가진 JSON 하나로 답합니다: bundle, summary, idStatus(각 항목 id·status·remaining), changedFiles, verification(각 항목 command·exitCode·result), unresolved, needsUserDecision, qaDocPath. 리뷰 단계는 다음 필드를 가진 JSON 하나로 답합니다: verdict("pass" 또는 "needs-fix"), blocking(각 항목 file·line·ids·problem·failureScenario·fix), nonBlocking, statusOverclaims.

## 1단계: impl:fix-desktop-19:registry-view (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-19" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 (브랜치 lane/fix-desktop-19) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19 만 씁니다.
- 다른 lane(fix-desktop-11)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/HANDOFF.md 는 읽지 않습니다.
# 저가 모델 구간 수정 lane 의 공통 배경 (2026-12-13, 아래 경로는 이 lane worktree 기준 상대 경로)

2026-12-04 이후 저가 모델이 구현한 구간(62694902..3b5fdeef)을 2026-12-13 에 독립 검토했고, finding 192건 중 confirmed 180건과 uncertain 7건이 나왔습니다. 이 lane 은 그 결함을 고칩니다. 새 기능을 만들지 않습니다.

- 검토 요약: docs/quality-assurance/2026-12-13-native-cheap-model-range-review.md
- 이 묶음이 고칠 finding 의 전문(인용 코드, 실패 시나리오, 수정 제안, 확인 명령, 반증 검증 사유): 묶음 지시에 적힌 docs/utils/2026-12-13-native-fix-lanes/findings/<lane>-<묶음>.md. 이 파일을 처음에 끝까지 읽습니다.
- 사용자 결정: docs/acknowledge/2026-12-13-native-review-session-instructions.md ("확인된 결함 모두 수정")
- 원격 브라우저 클라이언트 사양: docs/research/2026-12-03-native-remote-web-unfreeze-spec.md. 원격에서 숨기거나 막는 범위는 1.4·1.5절입니다.

## finding 하나를 다루는 순서

1. 인용된 파일과 줄을 직접 읽어 결함이 지금 코드에 그대로 있는지 확인합니다. 줄 번호는 검토 시점(3b5fdeef) 기준이므로 앞 묶음의 수정으로 밀렸을 수 있습니다.
2. 원본 동작을 확인합니다. 원본 TS 는 src/, 서버 쪽 계약은 native/taide-native-app/src/remote-\*.rs 와 crates/ 입니다. finding 의 수정 제안은 제안일 뿐이고, 원본과 다르면 원본을 따릅니다.
3. 결함이 맞으면 실패하는 검사를 먼저 쓰고 실제로 실행해 실패를 확인한 뒤 고칩니다. 실패 출력과 통과 출력을 QA 문서에 적습니다.
4. 확인해 보니 결함이 아니면 고치지 않습니다. idStatus 의 status 를 "refuted"로 적고 remaining 에 읽은 파일과 줄을 근거로 적습니다.
5. uncertain 으로 표시된 finding 은 검사를 써서 판정합니다. 결함이면 고치고, 아니면 그 검사를 남기고 "refuted"로 적습니다.
6. overclaim finding 은 QA 문서와 기능표의 해당 문장·행을 실제 코드와 검사에 맞게 고칩니다. 코드를 고쳐 주장이 참이 됐으면 근거(검사 이름과 통과 수)를 붙입니다.

idStatus 의 id 는 finding id(예: base-protocol-1)를 그대로 쓰고, status 는 fixed, refuted, partial, deferred 중 하나입니다. partial 과 deferred 는 remaining 에 남은 것과 이유를 정확히 적습니다. 같은 결함을 가리키는 중복 finding 은 각각 id 를 따로 적되 같은 수정으로 닫습니다.

## 검사 원칙 (이번 검토에서 기존 검사가 결함을 못 잡은 이유를 반복하지 않기 위한 것)

- 서버가 보내는 값을 넣는 검사는 서버 코드가 실제로 만드는 형태를 씁니다. 서버 쪽 직렬화 코드나 taide_model 타입에서 형태를 확인하고, 가능하면 그 타입을 직렬화해서 fixture 를 만듭니다. 손으로 지어낸 JSON 을 쓰지 않습니다.
- 클라이언트가 보내는 인자를 단언하는 검사는 서버 DTO 로 역직렬화되는지까지 확인합니다. 구현이 만든 문자열을 기대값으로 복사하지 않습니다.
- 배선 결함을 잡으려면 진입 경로를 지나야 합니다. 원격은 BrowserShell::poll → BrowserWorkbench::poll → BrowserEditor::poll → 영역 상태, 데스크톱은 실제 App 경로입니다. 상태 함수만 직접 부르는 검사는 보조로만 씁니다.
- 검사 이름이 말하는 동작을 실제로 단언합니다. 이름이 실패 경로면 실패 경로를 지납니다.
- 제한 시간 늘리기, 재시도, sleep 으로 맞추기, #[allow]·#[expect]·#[ignore], cfg 로 끄기, 단언 삭제를 쓰지 않습니다.

## 규칙

- 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만 씁니다. 원본 결함은 재현하지 않고 근거를 QA 에 적습니다.
- 이 묶음의 finding 을 고치는 데 필요한 변경만 합니다. 묶음 지시의 "이 lane 이 고치는 파일" 밖의 파일은 꼭 필요한 최소 변경만 하고 QA 에 사유를 적습니다. 다른 lane 이 같은 시간에 다른 파일을 고치고 있습니다.
- 데스크톱 동작을 바꾸지 않습니다. UI crate 나 앱 crate 를 고치면 고치기 전 통과 수를 먼저 기록하고, 고친 뒤 데스크톱 쪽 검사(UI crate 전체, 해당 앱 lib 필터)가 같은 수 이상으로 통과해야 합니다.
- Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 새 의존이나 feature 가 꼭 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). 의미 있는 리터럴은 상수로 둡니다.
- 네트워크, GUI 실행, 브라우저 실행, 실제 사용자 데이터·Keychain·휴지통을 쓰지 않습니다. .env·secrets/·키 파일을 읽거나 쓰거나 출력하지 않습니다.
- 브라우저에서만 확인되는 것은 자동 검사로 대신했다고 쓰지 않고 QA 문서에 실기 항목(조작, 기대 결과, 근거)으로 적습니다.
- 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다. 한 묶음에서 다 못 하면 컴파일과 기존 검사가 통과하는 상태로 마무리하고 남은 finding 을 unresolved 에 id 와 함께 적습니다.
- 결과는 묶음마다 QA 문서 docs/quality-assurance/<날짜>-native-lane-<lane>-<묶음키>.md 에 씁니다: finding 별 판정 표(id, 판정, 고친 파일, 검사 이름), 원본 근거, 실패 검사 → 통과 기록, 원본과 다르게 둔 점, 사용자 실기 항목, 테스트 부채.
- 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md)는 이번 묶음이 근거를 바꾼 행만 고칩니다. 상단 합계 표는 건드리지 않습니다.

# 이 lane(fix-desktop-19)의 범위
사용자가 2026-12-16 에 고른 단축키 11개를 새 명령과 함께 더합니다. 근거와 메인 채택 결정은 docs/acknowledge/2026-12-16-native-shortcut-new-commands.md 에 있고 이 문서가 정본입니다. 먼저 끝까지 읽습니다. 표의 '동작'과 '이유' 칸은 메인 채택 결정이므로 다시 판단하지 않고 그대로 구현합니다. 표의 명령 id 는 제안이고, 명령 등록부의 기존 관례와 어긋나면 관례에 맞춰 확정한 뒤 QA 에 적습니다.

출발점은 fix-desktop-15 의 QA 두 개입니다: docs/quality-assurance/2026-12-15-native-lane-fix-desktop-15-additions.md(2절 원본 근거, 3절 ⌘O·⌘, 를 더한 방법, 4절 후보 판정 조건, 5절 원본과 다르게 둔 점)와 2026-12-15-native-lane-fix-desktop-15-audit.md(단축키 전수 검사의 구조, 8절). fix-desktop-16 의 cursors-keys QA(docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-cursors-keys.md)도 함께 읽습니다. 그 lane 이 단축키 전수 검사에 보조 창 편집기 포커스 열(43행)을 더했으므로 이 lane 이 더하는 행은 그 열에도 들어가야 합니다. 그 QA 9절의 테스트 부채 둘은 이 lane 에서도 그대로입니다: 보조 창에서 편집기 밖에 초점이 있을 때의 열은 하네스가 보조 창 초점을 비울 수 없어 없고, 기존 보조 창 검사 도우미 main_unfocused_step 은 메인 창 입력의 viewports 를 비워 둡니다(이 도우미로 보조 창 chord 를 단언하면 실제 앱과 다르게 실패할 수 있으므로, fix-desktop-16 이 전수 검사에서 쓴 방식을 따릅니다).

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표의 기존 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 결정 문서와 위 QA 를 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다.

## 조사로 확인한 위치(커밋 a3b0430c 기준. 줄 번호는 병합으로 달라질 수 있으므로 이름으로 다시 찾습니다)
- 원본 키맵: src/shared/lib/keymap/keymap.ts 97-243 APP_KEYMAP 41개, 포커스 조건 src/shared/lib/keymap/keymap-context.ts 28-29(editorTextFocus, terminalFocus). ⌘K 로 시작하는 chord 는 when '!terminalFocus'.
- native 키맵과 명령: native/taide-native-ui/src/keymap-defaults.json(43행 = 원본 41 + open-folder + settings.open), keybinding-commands.json(212행), command-registry.rs, keybinding-catalog.rs, keymap.rs, 앱 native/taide-native-app/src/shell_keymap.rs, command-dispatch.rs. 단축키 전수 검사는 앱 application-shortcut-audit-tests.rs, UI keymap-audit-tests.rs.
- untitled 탭: UI shell.rs 의 crate::intents::editor::Intent::NewUntitled { project, pane }(탭 막대 메뉴), 앱 domains/editor.rs 의 Command::NewUntitled·Command::OpenUntitled·Command::SaveUntitled. 원본 src/features/tab/tab-bar-menu-items.ts 44행(tab.newUntitledFile).
- 저장: 앱 domains/editor.rs 의 Command::Save { path, snapshot }, 저장 대화상자 file-dialogs.rs(rfd save_file 과 주입 포트). 원본 src/widgets/editor-pane/untitled-pane.tsx 122-124행 handleSaveAs, editor-pane.tsx 190-220행(사라진 원본의 초안을 다른 경로에 저장하면 그 경로를 자기 탭으로 엶).
- 탭 고정: UI commands.rs 의 ShellMutation::PinTab { tab, pinned }, shell.rs 의 탭 메뉴.
- 창: 새 보조 창은 shell_keymap.rs 의 WindowMove::NewWindow → TabWindowTarget::NewAuxiliary 와 명령 tab.moveToNewWindow, 창 닫기 요청 처리는 application.rs(close_requested, CancelClose)와 domains/shell.rs(보조 창의 close_requested), 전체 화면은 app-menu.rs 의 Standard::Fullscreen·app-menu-bar.rs 의 PredefinedMenuItem::fullscreen 과 zen.rs 의 Fullscreen.
- 줄 바꿈: crates/taide-model/src/settings.rs 의 editor_word_wrap, UI settings-code-controls.rs·presentation.rs, 문구 settings.editorWordWrap.
- Problems 패널: 앱 problems.rs(상태바 토글, 문구 problems.toggleAriaLabel), domains/editor.rs 의 problems_open(slot).
- 위치 이력: 원본 src/ 에 없습니다(navigationHistory, goBack, navigateBack 으로 찾아 0건). 위치 이동은 fix-desktop-4 가 정리한 '열고 이동' 경로(docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-navigation.md)를 씁니다.

## 공통 규칙(모든 묶음)
1. 더한 명령은 명령 팔레트와 키 바인딩 편집기에 행으로 보이고, 다시 지정·초기화·해제가 됩니다. fix-desktop-15 가 settings.open 에 쓴 방식(명령과 같은 id 의 키맵 항목이 기본 키)을 따릅니다.
2. 원본 대조 검사(command_registry는_원본_전체명령의_등록순서_메타데이터와_플랫폼등록을_보존한다 와 같은 종류)는 원본에서 온 부분이 그대로임을 계속 단언해야 합니다. 더한 명령은 원본 fixture 를 고쳐 끼워 넣지 말고, 따로 선언한 'native 추가' 목록과 정확히 일치함을 단언하는 방식으로 둡니다. 구조를 첫 묶음에서 정하고 뒤 묶음이 같은 구조에 더합니다.
3. 포커스 규칙은 결정 문서 표에 따로 적지 않은 한 quick-open 과 같습니다(when 없음). 따로 적은 것: 줄 바꿈 토글은 editorTextFocus, 뒤로·앞으로와 탭 고정 chord 는 '!terminalFocus', ⌘N·⇧⌘N 은 탐색기 포커스에서 탐색기의 새 파일·새 폴더가 그대로 먼저.
4. 키 겹침: 더하는 키마다 fix-desktop-15 의 소유자 검사(앱 키맵, 편집기 mac·win·linux 키, 키 바인딩 편집기 모든 행, 편집기 위젯 단축키, 터미널·탐색기·편집기 본문의 고정 키)로 소유자가 없음을 단언합니다. 겹치면 고치지 말고 멈춰 그 항목만 unresolved 에 적습니다(탐색기의 ⌘N·⇧⌘N 은 결정된 예외).
5. 다른 OS: ⌘ 는 mod 로 적어 Ctrl 이 됩니다. 치환 결과가 기존 키와 겹치는 두 항목(뒤로·앞으로의 Ctrl+- 는 font-size-down, 전체 화면의 Ctrl+F 는 find)은 키맵 형식이 OS 별 기본 키를 담을 수 있으면 VS Code 의 Windows 값(Alt+Left·Alt+Right, F11)을 쓰고, 담지 못하면 형식을 넓히지 말고 다른 OS 에서는 기본 키 없이 둡니다. 어느 쪽이든 세 OS 의 키 집합에서 겹침이 없음을 검사로 단언하고 QA 의 '원본과 다르게 둔 점'에 적습니다. 이 환경(mac)에서 실행하지 못한 것은 테스트 부채에 적습니다.
6. 문구: 뜻이 정확히 맞는 기존 카탈로그 키가 있으면 씁니다(후보: tab.newUntitledFile, tab.saveAsTitle, tab.moveToNewWindow, problems.toggleAriaLabel, settings.editorWordWrap, tab.pin·tab.unpin). 명령 제목으로 읽었을 때 뜻이 달라지면 새 키를 crates/taide-locale/resources/locales 의 en.json·ko.json·ja.json 세 파일에 같은 키로 더합니다(카탈로그 검사와 정렬 규칙을 따름). 새 키 목록을 QA 에 표로 적습니다.
7. 단축키 전수 검사(앱 단축키 × 포커스 조건)에 더한 행을 모두 넣습니다. 검사 자료에서 빠진 행이 있으면 실패하게 되어 있는지 확인합니다.
8. 기능표: 영역 commands-ui 의 마지막 행 뒤에 새 행을 더합니다(지금 마지막은 commands-ui-104. 묶음 지시가 번호를 줍니다). 원본 근거 칸은 '원본에 없음, 2026-12-16 사용자 지시(docs/acknowledge/2026-12-16-native-shortcut-new-commands.md)'. 상단 합계 표와 머리말은 건드리지 않습니다(메인이 병합 때 고칩니다). 실제 키 입력은 사용자 실기로만 확인되므로 자동 검사가 명령 실행 경로와 키 판정을 모두 단언할 때만 complete 로 적고, 아니면 partial 로 적습니다.
9. 기존 검사가 '이 키는 아무 일도 하지 않는다'를 고정하고 있으면(예: 실제_app_편집기_본문의_cmd_n은_원본처럼_새_untitled_탭을_만들지_않는다) 새 결정에 맞게 고치고, 고친 검사와 이유를 QA 의 '기존 검사를 바꾼 이유'에 적습니다.

## 경계
- fix-desktop-16·17·18 은 이미 병합돼 이 lane 의 기준에 들어 있습니다. 16 은 우클릭 메뉴를 공용 ui_menu 경로로 모으고 분할선의 색·초점 규칙을 바꿨으며 단축키 전수 검사를 넓혔습니다. 17 은 problems.rs 의 머리 줄, file-loading.rs 의 누락 초안 띠, 설정 화면 여러 곳, breadcrumbs 의 스크롤 막대를 고쳤습니다. 이 lane 은 그 동작과 검사를 바꾸지 않고, 그 파일들에는 명령 실행에 필요한 최소 변경만 합니다.
- 같은 시간에 fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사를 고칩니다(application-typescript-tests.rs, application-colors-tests.rs, application-git-diff-tests.rs, application-minimap-tests.rs, application-settings-editor-display-tests.rs, application-unicode-links-tests.rs, editor-typescript*.rs 와 startup·settings_plugins·json·terminal_agent·git_graph·git_changes·inlay_hints 검사 파일). 이 lane 은 그 파일들을 고치지 않고 새 단언은 새 검사 파일에 둡니다. 줄 바꿈 설정의 기존 검사가 application-settings-editor-display-tests.rs 에 있더라도 그 파일은 읽기만 합니다. 그 파일들의 검사 도우미를 새로 가져다 쓸 때는 서명이 바뀔 수 있으므로 가져오는 도우미 목록을 QA 에 적습니다.
- 부하에서 흔들린 적이 있는 기존 검사: auxiliary_window_tests 의 보조 창 theme preview 검사가 필터 실행에서 10초 시간 초과로 실패하고 단독 재실행에서는 통과한 기록이 있습니다(fix-desktop-16 cursors-keys QA 11절). 이 lane 의 실행에서 같은 실패가 나오면 고치지 말고, 단독 재실행 결과와 이 lane 의 변경이 원인이 아닌 근거를 unresolved 에 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 새 의존이나 feature 가 꼭 필요하면 구현하지 말고 needsUserDecision 에 적습니다. 루트 workspace 의 crate 는 --manifest-path <worktree>/Cargo.toml -p <crate> 로 부릅니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 이 lane 은 사용자 지시로 원본에 없는 명령과 단축키를 더합니다. '새 기능·디자인 추가 금지'는 결정 문서의 표가 정한 범위에는 적용하지 않고, 그 밖의 새 기능·새 화면·새 문구에는 그대로 적용합니다. 공용 crate 가운데 crates/taide-locale 의 문구 카탈로그(en, ko, ja)에 새 키를 더할 수 있습니다. 그 밖의 crates/ 와 src-tauri, src/ 는 고치지 않습니다(꼭 필요하면 구현하지 말고 unresolved 에 적습니다). 생성 바인딩 src/shared/api/bindings.ts 가 바뀌면 안 됩니다(바뀌었다면 범위를 벗어난 것이므로 되돌립니다). 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다. 저장 대화상자와 창 닫기·전체 화면은 실제 OS 대화상자나 실제 창을 띄우지 않고 기존 주입 포트와 viewport 명령 관찰로 검사합니다.

# 이번 묶음 (fix-desktop-19 1/4: registry-view)
대상 ID: k19-additions-structure, k19-toggle-word-wrap, k19-toggle-problems, k19-toggle-panel
더한 명령을 담는 구조를 정하고 보기 전환 세 개를 넣습니다.

k19-additions-structure: 공통 규칙 1·2·7 의 구조를 만듭니다. 지금 open-folder 와 settings.open 이 원본 41개 뒤에 어떻게 들어가 있는지(keymap-defaults.json 끝, keybinding-catalog.rs 의 rows, 원본 대조 검사가 두 행을 어떻게 다루는지)를 먼저 읽고, 같은 방식으로 뒤 묶음까지 11개가 더 들어가도 원본 대조가 유지되는 구조인지 판정합니다. 부족하면 'native 추가' 목록을 한 곳에 선언하고 검사가 그 목록과 등록부·키맵·전수 검사 자료의 일치를 단언하게 고칩니다. 명령을 새로 등록하는 경로(등록부 행, Run 변형, 앱 command_dispatch 의 accepts·intent)를 open-folder·settings.open 과 같은 자리에 둡니다.
k19-toggle-word-wrap: 명령 view.toggleWordWrap, 기본 키 ⌥Z(alt+z), when editorTextFocus. 설정 editorWordWrap 을 뒤집어 저장합니다. 설정 화면의 줄 바꿈 스위치가 쓰는 patch 경로를 그대로 씁니다(새 저장 경로를 만들지 않음). 검사: 편집기 포커스에서 키 → 설정 값이 뒤집히고 열려 있는 편집기의 줄 바꿈 표시가 바뀜, 한 번 더 → 원래대로, 터미널 포커스와 입력칸 포커스에서는 명령이 실행되지 않고 키가 그 위젯으로 감(터미널에는 원래 가던 바이트, 입력칸에는 글자). native 키맵의 when 이 editorTextFocus 를 지원하지 않으면 원본 keymap-context.ts 28행의 뜻(코드 편집기 안에 포커스)으로 같은 조건을 더하고 QA 에 적습니다.
k19-toggle-problems: 명령 view.toggleProblems, 기본 키 ⇧⌘M(mod+shift+m). 포커스된 slot 의 Problems 패널을 상태바 토글 버튼과 같은 경로로 여닫습니다. 프로젝트가 없거나 포커스된 slot 이 없으면 아무 일도 하지 않습니다(오류 toast 없음). 검사: 닫힌 상태에서 키 → 그 slot 만 열림(다른 slot 은 그대로), 다시 키 → 닫힘, 보조 창 포커스에서의 동작은 상태바 버튼이 보조 창에 있는지에 맞춤(없으면 무동작).
k19-toggle-panel: 명령 view.togglePanel, 기본 키 ⌘J(mod+j). k19-toggle-problems 와 같은 동작입니다(아래쪽 패널이 Problems 하나뿐). 두 명령이 같은 실행 경로 하나를 부르게 합니다(판정을 복사하지 않음).

완료 조건: 실패 검사 → 통과 기록, 고치기 전후 통과 수. UI cargo check --quiet --all-targets --features native-host,inspection, UI 전체 검사(-- --skip snippet_ --skip 설치된_monaco), 앱 cargo check --quiet --all-targets(기본과 --features inspection), 앱 lib 의 keymap·commands·shortcut_audit·settings·problems 필터(-- --test-threads=2), 루트 workspace 의 -p taide-locale 검사, UI·앱 clippy -D warnings, fmt --check 종료 코드 0. 기능표에 commands-ui-105(줄 바꿈 토글), commands-ui-106(문제 보기), commands-ui-107(패널 토글) 행을 더합니다.
QA 문서: docs/quality-assurance/2026-12-16-native-lane-fix-desktop-19-registry-view.md(더한 구조의 설명, 명령별 판정 표, 키 소유자 검사 결과, 새 문구 키 표, 원본과 다르게 둔 점, 사용자 실기 항목)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/quality-assurance/2026-12-16-native-lane-fix-desktop-19-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-16)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "registry-view" 입니다.
````

## 2단계: impl:fix-desktop-19:files (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-19" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 (브랜치 lane/fix-desktop-19) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19 만 씁니다.
- 다른 lane(fix-desktop-11)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/HANDOFF.md 는 읽지 않습니다.
# 저가 모델 구간 수정 lane 의 공통 배경 (2026-12-13, 아래 경로는 이 lane worktree 기준 상대 경로)

2026-12-04 이후 저가 모델이 구현한 구간(62694902..3b5fdeef)을 2026-12-13 에 독립 검토했고, finding 192건 중 confirmed 180건과 uncertain 7건이 나왔습니다. 이 lane 은 그 결함을 고칩니다. 새 기능을 만들지 않습니다.

- 검토 요약: docs/quality-assurance/2026-12-13-native-cheap-model-range-review.md
- 이 묶음이 고칠 finding 의 전문(인용 코드, 실패 시나리오, 수정 제안, 확인 명령, 반증 검증 사유): 묶음 지시에 적힌 docs/utils/2026-12-13-native-fix-lanes/findings/<lane>-<묶음>.md. 이 파일을 처음에 끝까지 읽습니다.
- 사용자 결정: docs/acknowledge/2026-12-13-native-review-session-instructions.md ("확인된 결함 모두 수정")
- 원격 브라우저 클라이언트 사양: docs/research/2026-12-03-native-remote-web-unfreeze-spec.md. 원격에서 숨기거나 막는 범위는 1.4·1.5절입니다.

## finding 하나를 다루는 순서

1. 인용된 파일과 줄을 직접 읽어 결함이 지금 코드에 그대로 있는지 확인합니다. 줄 번호는 검토 시점(3b5fdeef) 기준이므로 앞 묶음의 수정으로 밀렸을 수 있습니다.
2. 원본 동작을 확인합니다. 원본 TS 는 src/, 서버 쪽 계약은 native/taide-native-app/src/remote-\*.rs 와 crates/ 입니다. finding 의 수정 제안은 제안일 뿐이고, 원본과 다르면 원본을 따릅니다.
3. 결함이 맞으면 실패하는 검사를 먼저 쓰고 실제로 실행해 실패를 확인한 뒤 고칩니다. 실패 출력과 통과 출력을 QA 문서에 적습니다.
4. 확인해 보니 결함이 아니면 고치지 않습니다. idStatus 의 status 를 "refuted"로 적고 remaining 에 읽은 파일과 줄을 근거로 적습니다.
5. uncertain 으로 표시된 finding 은 검사를 써서 판정합니다. 결함이면 고치고, 아니면 그 검사를 남기고 "refuted"로 적습니다.
6. overclaim finding 은 QA 문서와 기능표의 해당 문장·행을 실제 코드와 검사에 맞게 고칩니다. 코드를 고쳐 주장이 참이 됐으면 근거(검사 이름과 통과 수)를 붙입니다.

idStatus 의 id 는 finding id(예: base-protocol-1)를 그대로 쓰고, status 는 fixed, refuted, partial, deferred 중 하나입니다. partial 과 deferred 는 remaining 에 남은 것과 이유를 정확히 적습니다. 같은 결함을 가리키는 중복 finding 은 각각 id 를 따로 적되 같은 수정으로 닫습니다.

## 검사 원칙 (이번 검토에서 기존 검사가 결함을 못 잡은 이유를 반복하지 않기 위한 것)

- 서버가 보내는 값을 넣는 검사는 서버 코드가 실제로 만드는 형태를 씁니다. 서버 쪽 직렬화 코드나 taide_model 타입에서 형태를 확인하고, 가능하면 그 타입을 직렬화해서 fixture 를 만듭니다. 손으로 지어낸 JSON 을 쓰지 않습니다.
- 클라이언트가 보내는 인자를 단언하는 검사는 서버 DTO 로 역직렬화되는지까지 확인합니다. 구현이 만든 문자열을 기대값으로 복사하지 않습니다.
- 배선 결함을 잡으려면 진입 경로를 지나야 합니다. 원격은 BrowserShell::poll → BrowserWorkbench::poll → BrowserEditor::poll → 영역 상태, 데스크톱은 실제 App 경로입니다. 상태 함수만 직접 부르는 검사는 보조로만 씁니다.
- 검사 이름이 말하는 동작을 실제로 단언합니다. 이름이 실패 경로면 실패 경로를 지납니다.
- 제한 시간 늘리기, 재시도, sleep 으로 맞추기, #[allow]·#[expect]·#[ignore], cfg 로 끄기, 단언 삭제를 쓰지 않습니다.

## 규칙

- 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만 씁니다. 원본 결함은 재현하지 않고 근거를 QA 에 적습니다.
- 이 묶음의 finding 을 고치는 데 필요한 변경만 합니다. 묶음 지시의 "이 lane 이 고치는 파일" 밖의 파일은 꼭 필요한 최소 변경만 하고 QA 에 사유를 적습니다. 다른 lane 이 같은 시간에 다른 파일을 고치고 있습니다.
- 데스크톱 동작을 바꾸지 않습니다. UI crate 나 앱 crate 를 고치면 고치기 전 통과 수를 먼저 기록하고, 고친 뒤 데스크톱 쪽 검사(UI crate 전체, 해당 앱 lib 필터)가 같은 수 이상으로 통과해야 합니다.
- Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 새 의존이나 feature 가 꼭 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). 의미 있는 리터럴은 상수로 둡니다.
- 네트워크, GUI 실행, 브라우저 실행, 실제 사용자 데이터·Keychain·휴지통을 쓰지 않습니다. .env·secrets/·키 파일을 읽거나 쓰거나 출력하지 않습니다.
- 브라우저에서만 확인되는 것은 자동 검사로 대신했다고 쓰지 않고 QA 문서에 실기 항목(조작, 기대 결과, 근거)으로 적습니다.
- 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다. 한 묶음에서 다 못 하면 컴파일과 기존 검사가 통과하는 상태로 마무리하고 남은 finding 을 unresolved 에 id 와 함께 적습니다.
- 결과는 묶음마다 QA 문서 docs/quality-assurance/<날짜>-native-lane-<lane>-<묶음키>.md 에 씁니다: finding 별 판정 표(id, 판정, 고친 파일, 검사 이름), 원본 근거, 실패 검사 → 통과 기록, 원본과 다르게 둔 점, 사용자 실기 항목, 테스트 부채.
- 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md)는 이번 묶음이 근거를 바꾼 행만 고칩니다. 상단 합계 표는 건드리지 않습니다.

# 이 lane(fix-desktop-19)의 범위
사용자가 2026-12-16 에 고른 단축키 11개를 새 명령과 함께 더합니다. 근거와 메인 채택 결정은 docs/acknowledge/2026-12-16-native-shortcut-new-commands.md 에 있고 이 문서가 정본입니다. 먼저 끝까지 읽습니다. 표의 '동작'과 '이유' 칸은 메인 채택 결정이므로 다시 판단하지 않고 그대로 구현합니다. 표의 명령 id 는 제안이고, 명령 등록부의 기존 관례와 어긋나면 관례에 맞춰 확정한 뒤 QA 에 적습니다.

출발점은 fix-desktop-15 의 QA 두 개입니다: docs/quality-assurance/2026-12-15-native-lane-fix-desktop-15-additions.md(2절 원본 근거, 3절 ⌘O·⌘, 를 더한 방법, 4절 후보 판정 조건, 5절 원본과 다르게 둔 점)와 2026-12-15-native-lane-fix-desktop-15-audit.md(단축키 전수 검사의 구조, 8절). fix-desktop-16 의 cursors-keys QA(docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-cursors-keys.md)도 함께 읽습니다. 그 lane 이 단축키 전수 검사에 보조 창 편집기 포커스 열(43행)을 더했으므로 이 lane 이 더하는 행은 그 열에도 들어가야 합니다. 그 QA 9절의 테스트 부채 둘은 이 lane 에서도 그대로입니다: 보조 창에서 편집기 밖에 초점이 있을 때의 열은 하네스가 보조 창 초점을 비울 수 없어 없고, 기존 보조 창 검사 도우미 main_unfocused_step 은 메인 창 입력의 viewports 를 비워 둡니다(이 도우미로 보조 창 chord 를 단언하면 실제 앱과 다르게 실패할 수 있으므로, fix-desktop-16 이 전수 검사에서 쓴 방식을 따릅니다).

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표의 기존 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 결정 문서와 위 QA 를 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다.

## 조사로 확인한 위치(커밋 a3b0430c 기준. 줄 번호는 병합으로 달라질 수 있으므로 이름으로 다시 찾습니다)
- 원본 키맵: src/shared/lib/keymap/keymap.ts 97-243 APP_KEYMAP 41개, 포커스 조건 src/shared/lib/keymap/keymap-context.ts 28-29(editorTextFocus, terminalFocus). ⌘K 로 시작하는 chord 는 when '!terminalFocus'.
- native 키맵과 명령: native/taide-native-ui/src/keymap-defaults.json(43행 = 원본 41 + open-folder + settings.open), keybinding-commands.json(212행), command-registry.rs, keybinding-catalog.rs, keymap.rs, 앱 native/taide-native-app/src/shell_keymap.rs, command-dispatch.rs. 단축키 전수 검사는 앱 application-shortcut-audit-tests.rs, UI keymap-audit-tests.rs.
- untitled 탭: UI shell.rs 의 crate::intents::editor::Intent::NewUntitled { project, pane }(탭 막대 메뉴), 앱 domains/editor.rs 의 Command::NewUntitled·Command::OpenUntitled·Command::SaveUntitled. 원본 src/features/tab/tab-bar-menu-items.ts 44행(tab.newUntitledFile).
- 저장: 앱 domains/editor.rs 의 Command::Save { path, snapshot }, 저장 대화상자 file-dialogs.rs(rfd save_file 과 주입 포트). 원본 src/widgets/editor-pane/untitled-pane.tsx 122-124행 handleSaveAs, editor-pane.tsx 190-220행(사라진 원본의 초안을 다른 경로에 저장하면 그 경로를 자기 탭으로 엶).
- 탭 고정: UI commands.rs 의 ShellMutation::PinTab { tab, pinned }, shell.rs 의 탭 메뉴.
- 창: 새 보조 창은 shell_keymap.rs 의 WindowMove::NewWindow → TabWindowTarget::NewAuxiliary 와 명령 tab.moveToNewWindow, 창 닫기 요청 처리는 application.rs(close_requested, CancelClose)와 domains/shell.rs(보조 창의 close_requested), 전체 화면은 app-menu.rs 의 Standard::Fullscreen·app-menu-bar.rs 의 PredefinedMenuItem::fullscreen 과 zen.rs 의 Fullscreen.
- 줄 바꿈: crates/taide-model/src/settings.rs 의 editor_word_wrap, UI settings-code-controls.rs·presentation.rs, 문구 settings.editorWordWrap.
- Problems 패널: 앱 problems.rs(상태바 토글, 문구 problems.toggleAriaLabel), domains/editor.rs 의 problems_open(slot).
- 위치 이력: 원본 src/ 에 없습니다(navigationHistory, goBack, navigateBack 으로 찾아 0건). 위치 이동은 fix-desktop-4 가 정리한 '열고 이동' 경로(docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-navigation.md)를 씁니다.

## 공통 규칙(모든 묶음)
1. 더한 명령은 명령 팔레트와 키 바인딩 편집기에 행으로 보이고, 다시 지정·초기화·해제가 됩니다. fix-desktop-15 가 settings.open 에 쓴 방식(명령과 같은 id 의 키맵 항목이 기본 키)을 따릅니다.
2. 원본 대조 검사(command_registry는_원본_전체명령의_등록순서_메타데이터와_플랫폼등록을_보존한다 와 같은 종류)는 원본에서 온 부분이 그대로임을 계속 단언해야 합니다. 더한 명령은 원본 fixture 를 고쳐 끼워 넣지 말고, 따로 선언한 'native 추가' 목록과 정확히 일치함을 단언하는 방식으로 둡니다. 구조를 첫 묶음에서 정하고 뒤 묶음이 같은 구조에 더합니다.
3. 포커스 규칙은 결정 문서 표에 따로 적지 않은 한 quick-open 과 같습니다(when 없음). 따로 적은 것: 줄 바꿈 토글은 editorTextFocus, 뒤로·앞으로와 탭 고정 chord 는 '!terminalFocus', ⌘N·⇧⌘N 은 탐색기 포커스에서 탐색기의 새 파일·새 폴더가 그대로 먼저.
4. 키 겹침: 더하는 키마다 fix-desktop-15 의 소유자 검사(앱 키맵, 편집기 mac·win·linux 키, 키 바인딩 편집기 모든 행, 편집기 위젯 단축키, 터미널·탐색기·편집기 본문의 고정 키)로 소유자가 없음을 단언합니다. 겹치면 고치지 말고 멈춰 그 항목만 unresolved 에 적습니다(탐색기의 ⌘N·⇧⌘N 은 결정된 예외).
5. 다른 OS: ⌘ 는 mod 로 적어 Ctrl 이 됩니다. 치환 결과가 기존 키와 겹치는 두 항목(뒤로·앞으로의 Ctrl+- 는 font-size-down, 전체 화면의 Ctrl+F 는 find)은 키맵 형식이 OS 별 기본 키를 담을 수 있으면 VS Code 의 Windows 값(Alt+Left·Alt+Right, F11)을 쓰고, 담지 못하면 형식을 넓히지 말고 다른 OS 에서는 기본 키 없이 둡니다. 어느 쪽이든 세 OS 의 키 집합에서 겹침이 없음을 검사로 단언하고 QA 의 '원본과 다르게 둔 점'에 적습니다. 이 환경(mac)에서 실행하지 못한 것은 테스트 부채에 적습니다.
6. 문구: 뜻이 정확히 맞는 기존 카탈로그 키가 있으면 씁니다(후보: tab.newUntitledFile, tab.saveAsTitle, tab.moveToNewWindow, problems.toggleAriaLabel, settings.editorWordWrap, tab.pin·tab.unpin). 명령 제목으로 읽었을 때 뜻이 달라지면 새 키를 crates/taide-locale/resources/locales 의 en.json·ko.json·ja.json 세 파일에 같은 키로 더합니다(카탈로그 검사와 정렬 규칙을 따름). 새 키 목록을 QA 에 표로 적습니다.
7. 단축키 전수 검사(앱 단축키 × 포커스 조건)에 더한 행을 모두 넣습니다. 검사 자료에서 빠진 행이 있으면 실패하게 되어 있는지 확인합니다.
8. 기능표: 영역 commands-ui 의 마지막 행 뒤에 새 행을 더합니다(지금 마지막은 commands-ui-104. 묶음 지시가 번호를 줍니다). 원본 근거 칸은 '원본에 없음, 2026-12-16 사용자 지시(docs/acknowledge/2026-12-16-native-shortcut-new-commands.md)'. 상단 합계 표와 머리말은 건드리지 않습니다(메인이 병합 때 고칩니다). 실제 키 입력은 사용자 실기로만 확인되므로 자동 검사가 명령 실행 경로와 키 판정을 모두 단언할 때만 complete 로 적고, 아니면 partial 로 적습니다.
9. 기존 검사가 '이 키는 아무 일도 하지 않는다'를 고정하고 있으면(예: 실제_app_편집기_본문의_cmd_n은_원본처럼_새_untitled_탭을_만들지_않는다) 새 결정에 맞게 고치고, 고친 검사와 이유를 QA 의 '기존 검사를 바꾼 이유'에 적습니다.

## 경계
- fix-desktop-16·17·18 은 이미 병합돼 이 lane 의 기준에 들어 있습니다. 16 은 우클릭 메뉴를 공용 ui_menu 경로로 모으고 분할선의 색·초점 규칙을 바꿨으며 단축키 전수 검사를 넓혔습니다. 17 은 problems.rs 의 머리 줄, file-loading.rs 의 누락 초안 띠, 설정 화면 여러 곳, breadcrumbs 의 스크롤 막대를 고쳤습니다. 이 lane 은 그 동작과 검사를 바꾸지 않고, 그 파일들에는 명령 실행에 필요한 최소 변경만 합니다.
- 같은 시간에 fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사를 고칩니다(application-typescript-tests.rs, application-colors-tests.rs, application-git-diff-tests.rs, application-minimap-tests.rs, application-settings-editor-display-tests.rs, application-unicode-links-tests.rs, editor-typescript*.rs 와 startup·settings_plugins·json·terminal_agent·git_graph·git_changes·inlay_hints 검사 파일). 이 lane 은 그 파일들을 고치지 않고 새 단언은 새 검사 파일에 둡니다. 줄 바꿈 설정의 기존 검사가 application-settings-editor-display-tests.rs 에 있더라도 그 파일은 읽기만 합니다. 그 파일들의 검사 도우미를 새로 가져다 쓸 때는 서명이 바뀔 수 있으므로 가져오는 도우미 목록을 QA 에 적습니다.
- 부하에서 흔들린 적이 있는 기존 검사: auxiliary_window_tests 의 보조 창 theme preview 검사가 필터 실행에서 10초 시간 초과로 실패하고 단독 재실행에서는 통과한 기록이 있습니다(fix-desktop-16 cursors-keys QA 11절). 이 lane 의 실행에서 같은 실패가 나오면 고치지 말고, 단독 재실행 결과와 이 lane 의 변경이 원인이 아닌 근거를 unresolved 에 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 새 의존이나 feature 가 꼭 필요하면 구현하지 말고 needsUserDecision 에 적습니다. 루트 workspace 의 crate 는 --manifest-path <worktree>/Cargo.toml -p <crate> 로 부릅니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 이 lane 은 사용자 지시로 원본에 없는 명령과 단축키를 더합니다. '새 기능·디자인 추가 금지'는 결정 문서의 표가 정한 범위에는 적용하지 않고, 그 밖의 새 기능·새 화면·새 문구에는 그대로 적용합니다. 공용 crate 가운데 crates/taide-locale 의 문구 카탈로그(en, ko, ja)에 새 키를 더할 수 있습니다. 그 밖의 crates/ 와 src-tauri, src/ 는 고치지 않습니다(꼭 필요하면 구현하지 말고 unresolved 에 적습니다). 생성 바인딩 src/shared/api/bindings.ts 가 바뀌면 안 됩니다(바뀌었다면 범위를 벗어난 것이므로 되돌립니다). 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다. 저장 대화상자와 창 닫기·전체 화면은 실제 OS 대화상자나 실제 창을 띄우지 않고 기존 주입 포트와 viewport 명령 관찰로 검사합니다.

# 이번 묶음 (fix-desktop-19 2/4: files)
대상 ID: k19-new-untitled, k19-save-as, k19-save-all
파일 명령 세 개를 넣습니다. 앞 묶음의 QA 와 구조를 먼저 읽고 같은 구조에 더합니다.

k19-new-untitled: 명령 file.newUntitled, 기본 키 ⌘N(mod+n). 포커스된 pane 에 untitled 탭을 엽니다(탭 막대 메뉴의 New File 과 같은 Intent::NewUntitled { project, pane }). 탐색기에 포커스가 있으면 지금처럼 탐색기의 새 파일(탐색기 ⌘N)이 실행되고 이 명령은 실행되지 않습니다. 프로젝트가 없으면 다른 프로젝트 필요 명령과 같은 안내입니다. 기존 검사 실제_app_편집기_본문의_cmd_n은_원본처럼_새_untitled_탭을_만들지_않는다 는 새 결정에 맞게 고칩니다(공통 규칙 9). 검사: 편집기·터미널·빈 pane 포커스에서 키 → 그 pane 에 untitled 탭이 하나 생기고 활성, 탐색기 포커스에서 키 → 탐색기의 새 파일 입력이 시작되고 untitled 탭은 생기지 않음, 팔레트에서 실행 → 같은 결과.
k19-save-as: 명령 file.saveAs, 기본 키 ⇧⌘S(mod+shift+s). 활성 탭이 보통 파일 탭이면 저장 대화상자(제목 tab.saveAsTitle, 기본 경로는 지금 파일 경로)를 띄우고, 고른 경로에 지금 편집기 내용(저장하지 않은 변경 포함)을 씁니다. 그 뒤 고른 경로를 같은 pane 에 탭으로 엽니다(preview 가 아닌 보통 탭). 원래 탭은 그대로 둡니다(내용, 저장하지 않은 변경 표시, 커서). 같은 경로를 고르면 보통 저장(⌘S)과 같은 결과여야 합니다. 대화상자를 취소하면 아무 일도 없습니다. 활성 탭이 untitled 면 기존 untitled 저장(Command::SaveUntitled 경로)과 같은 동작이고 새 경로를 만들지 않습니다. 활성 탭이 파일 탭이 아니면(터미널, 미리보기, 설정 등) 아무 일도 하지 않습니다. 쓰기는 기존 저장이 쓰는 함수(프로젝트 안 경로 검증, 오류 변환)를 그대로 쓰고, 고른 경로가 열려 있는 프로젝트 밖이면 untitled 저장이 같은 경우에 하는 것과 같은 결과(같은 오류 문구 또는 같은 허용)를 냅니다. 먼저 untitled 저장이 그 경우 어떻게 하는지 코드와 검사로 확인해 QA 에 적습니다. 저장할 때의 서식 적용(format on save 같은 것)이 ⌘S 에 있으면, 다른 경로에 쓰는 내용에는 적용하지 않고 편집기의 지금 내용을 그대로 씁니다(원래 탭의 내용을 바꾸지 않기 위해). 대화상자는 기존 주입 포트로 검사합니다(실제 대화상자를 띄우지 않음). 검사: 다른 경로 → 새 파일에 내용이 쓰이고 새 탭이 활성, 원래 탭의 변경 표시 유지, 원래 파일의 디스크 내용 불변 / 같은 경로 → 저장되고 변경 표시 사라짐 / 취소 → 불변 / untitled → 기존 경로 / 쓰기 실패 → 기존 저장 실패와 같은 오류 toast, 새 탭 없음.
k19-save-all: 명령 file.saveAll, 기본 키 ⌥⌘S(mod+alt+s). 열려 있는 모든 프로젝트의 모든 pane 과 보조 창에서, 저장하지 않은 변경이 있는 파일 탭을 탭마다 ⌘S 와 같은 경로(Command::Save, 같은 서식 적용과 같은 오류 처리)로 저장합니다. 활성 탭이 아닌 탭도 포함합니다. 건너뛰는 것: untitled 탭, 그리고 ⌘S 가 그 탭에서 대화상자나 확인을 띄우는 상태(디스크와 충돌, 원본이 사라진 초안 등. 어떤 상태가 있는지 ⌘S 의 코드에서 확인해 QA 에 표로 적습니다). 건너뛴 탭은 변경 표시가 그대로 남습니다. 저장할 것이 없으면 아무 일도 하지 않습니다. 탭 하나의 저장 실패는 그 탭의 기존 오류 처리로 끝나고 나머지 탭의 저장을 막지 않습니다. 활성 탭이 아닌 탭의 내용을 ⌘S 와 같은 snapshot 으로 얻을 수 없는 구조라면(편집기 표면이 떠 있어야만 저장 가능) 저장 경로를 넓히지 말고 가능한 범위(각 pane 의 활성 탭과 내용이 메모리에 있는 탭)를 구현한 뒤, 빠진 범위를 unresolved 와 QA 에 재현 조건과 함께 적습니다. 검사: 두 프로젝트·두 pane·보조 창에 걸친 변경 탭 여러 개 → 모두 디스크에 쓰이고 변경 표시가 사라짐, untitled 와 충돌 상태 탭은 그대로, 한 탭의 쓰기 실패가 다른 탭을 막지 않음.

완료 조건: 실패 검사 → 통과 기록, 고치기 전후 통과 수. UI check·전체 검사(-- --skip snippet_ --skip 설치된_monaco), 앱 check(기본과 --features inspection), 앱 lib 의 keymap·commands·shortcut_audit·untitled·save·tab·auxiliary 필터(-- --test-threads=2), UI·앱 clippy -D warnings, fmt --check 종료 코드 0. 기능표에 commands-ui-108(새 파일), commands-ui-109(다른 이름으로 저장), commands-ui-110(모두 저장) 행을 더합니다.
QA 문서: docs/quality-assurance/2026-12-16-native-lane-fix-desktop-19-files.md(명령별 판정 표, 모두 저장이 건너뛰는 상태 표, 기존 검사를 바꾼 이유, 사용자 실기 항목)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/quality-assurance/2026-12-16-native-lane-fix-desktop-19-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-16)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "files" 입니다.
````

## 3단계: impl:fix-desktop-19:windows-tabs (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-19" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 (브랜치 lane/fix-desktop-19) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19 만 씁니다.
- 다른 lane(fix-desktop-11)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/HANDOFF.md 는 읽지 않습니다.
# 저가 모델 구간 수정 lane 의 공통 배경 (2026-12-13, 아래 경로는 이 lane worktree 기준 상대 경로)

2026-12-04 이후 저가 모델이 구현한 구간(62694902..3b5fdeef)을 2026-12-13 에 독립 검토했고, finding 192건 중 confirmed 180건과 uncertain 7건이 나왔습니다. 이 lane 은 그 결함을 고칩니다. 새 기능을 만들지 않습니다.

- 검토 요약: docs/quality-assurance/2026-12-13-native-cheap-model-range-review.md
- 이 묶음이 고칠 finding 의 전문(인용 코드, 실패 시나리오, 수정 제안, 확인 명령, 반증 검증 사유): 묶음 지시에 적힌 docs/utils/2026-12-13-native-fix-lanes/findings/<lane>-<묶음>.md. 이 파일을 처음에 끝까지 읽습니다.
- 사용자 결정: docs/acknowledge/2026-12-13-native-review-session-instructions.md ("확인된 결함 모두 수정")
- 원격 브라우저 클라이언트 사양: docs/research/2026-12-03-native-remote-web-unfreeze-spec.md. 원격에서 숨기거나 막는 범위는 1.4·1.5절입니다.

## finding 하나를 다루는 순서

1. 인용된 파일과 줄을 직접 읽어 결함이 지금 코드에 그대로 있는지 확인합니다. 줄 번호는 검토 시점(3b5fdeef) 기준이므로 앞 묶음의 수정으로 밀렸을 수 있습니다.
2. 원본 동작을 확인합니다. 원본 TS 는 src/, 서버 쪽 계약은 native/taide-native-app/src/remote-\*.rs 와 crates/ 입니다. finding 의 수정 제안은 제안일 뿐이고, 원본과 다르면 원본을 따릅니다.
3. 결함이 맞으면 실패하는 검사를 먼저 쓰고 실제로 실행해 실패를 확인한 뒤 고칩니다. 실패 출력과 통과 출력을 QA 문서에 적습니다.
4. 확인해 보니 결함이 아니면 고치지 않습니다. idStatus 의 status 를 "refuted"로 적고 remaining 에 읽은 파일과 줄을 근거로 적습니다.
5. uncertain 으로 표시된 finding 은 검사를 써서 판정합니다. 결함이면 고치고, 아니면 그 검사를 남기고 "refuted"로 적습니다.
6. overclaim finding 은 QA 문서와 기능표의 해당 문장·행을 실제 코드와 검사에 맞게 고칩니다. 코드를 고쳐 주장이 참이 됐으면 근거(검사 이름과 통과 수)를 붙입니다.

idStatus 의 id 는 finding id(예: base-protocol-1)를 그대로 쓰고, status 는 fixed, refuted, partial, deferred 중 하나입니다. partial 과 deferred 는 remaining 에 남은 것과 이유를 정확히 적습니다. 같은 결함을 가리키는 중복 finding 은 각각 id 를 따로 적되 같은 수정으로 닫습니다.

## 검사 원칙 (이번 검토에서 기존 검사가 결함을 못 잡은 이유를 반복하지 않기 위한 것)

- 서버가 보내는 값을 넣는 검사는 서버 코드가 실제로 만드는 형태를 씁니다. 서버 쪽 직렬화 코드나 taide_model 타입에서 형태를 확인하고, 가능하면 그 타입을 직렬화해서 fixture 를 만듭니다. 손으로 지어낸 JSON 을 쓰지 않습니다.
- 클라이언트가 보내는 인자를 단언하는 검사는 서버 DTO 로 역직렬화되는지까지 확인합니다. 구현이 만든 문자열을 기대값으로 복사하지 않습니다.
- 배선 결함을 잡으려면 진입 경로를 지나야 합니다. 원격은 BrowserShell::poll → BrowserWorkbench::poll → BrowserEditor::poll → 영역 상태, 데스크톱은 실제 App 경로입니다. 상태 함수만 직접 부르는 검사는 보조로만 씁니다.
- 검사 이름이 말하는 동작을 실제로 단언합니다. 이름이 실패 경로면 실패 경로를 지납니다.
- 제한 시간 늘리기, 재시도, sleep 으로 맞추기, #[allow]·#[expect]·#[ignore], cfg 로 끄기, 단언 삭제를 쓰지 않습니다.

## 규칙

- 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만 씁니다. 원본 결함은 재현하지 않고 근거를 QA 에 적습니다.
- 이 묶음의 finding 을 고치는 데 필요한 변경만 합니다. 묶음 지시의 "이 lane 이 고치는 파일" 밖의 파일은 꼭 필요한 최소 변경만 하고 QA 에 사유를 적습니다. 다른 lane 이 같은 시간에 다른 파일을 고치고 있습니다.
- 데스크톱 동작을 바꾸지 않습니다. UI crate 나 앱 crate 를 고치면 고치기 전 통과 수를 먼저 기록하고, 고친 뒤 데스크톱 쪽 검사(UI crate 전체, 해당 앱 lib 필터)가 같은 수 이상으로 통과해야 합니다.
- Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 새 의존이나 feature 가 꼭 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). 의미 있는 리터럴은 상수로 둡니다.
- 네트워크, GUI 실행, 브라우저 실행, 실제 사용자 데이터·Keychain·휴지통을 쓰지 않습니다. .env·secrets/·키 파일을 읽거나 쓰거나 출력하지 않습니다.
- 브라우저에서만 확인되는 것은 자동 검사로 대신했다고 쓰지 않고 QA 문서에 실기 항목(조작, 기대 결과, 근거)으로 적습니다.
- 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다. 한 묶음에서 다 못 하면 컴파일과 기존 검사가 통과하는 상태로 마무리하고 남은 finding 을 unresolved 에 id 와 함께 적습니다.
- 결과는 묶음마다 QA 문서 docs/quality-assurance/<날짜>-native-lane-<lane>-<묶음키>.md 에 씁니다: finding 별 판정 표(id, 판정, 고친 파일, 검사 이름), 원본 근거, 실패 검사 → 통과 기록, 원본과 다르게 둔 점, 사용자 실기 항목, 테스트 부채.
- 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md)는 이번 묶음이 근거를 바꾼 행만 고칩니다. 상단 합계 표는 건드리지 않습니다.

# 이 lane(fix-desktop-19)의 범위
사용자가 2026-12-16 에 고른 단축키 11개를 새 명령과 함께 더합니다. 근거와 메인 채택 결정은 docs/acknowledge/2026-12-16-native-shortcut-new-commands.md 에 있고 이 문서가 정본입니다. 먼저 끝까지 읽습니다. 표의 '동작'과 '이유' 칸은 메인 채택 결정이므로 다시 판단하지 않고 그대로 구현합니다. 표의 명령 id 는 제안이고, 명령 등록부의 기존 관례와 어긋나면 관례에 맞춰 확정한 뒤 QA 에 적습니다.

출발점은 fix-desktop-15 의 QA 두 개입니다: docs/quality-assurance/2026-12-15-native-lane-fix-desktop-15-additions.md(2절 원본 근거, 3절 ⌘O·⌘, 를 더한 방법, 4절 후보 판정 조건, 5절 원본과 다르게 둔 점)와 2026-12-15-native-lane-fix-desktop-15-audit.md(단축키 전수 검사의 구조, 8절). fix-desktop-16 의 cursors-keys QA(docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-cursors-keys.md)도 함께 읽습니다. 그 lane 이 단축키 전수 검사에 보조 창 편집기 포커스 열(43행)을 더했으므로 이 lane 이 더하는 행은 그 열에도 들어가야 합니다. 그 QA 9절의 테스트 부채 둘은 이 lane 에서도 그대로입니다: 보조 창에서 편집기 밖에 초점이 있을 때의 열은 하네스가 보조 창 초점을 비울 수 없어 없고, 기존 보조 창 검사 도우미 main_unfocused_step 은 메인 창 입력의 viewports 를 비워 둡니다(이 도우미로 보조 창 chord 를 단언하면 실제 앱과 다르게 실패할 수 있으므로, fix-desktop-16 이 전수 검사에서 쓴 방식을 따릅니다).

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표의 기존 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 결정 문서와 위 QA 를 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다.

## 조사로 확인한 위치(커밋 a3b0430c 기준. 줄 번호는 병합으로 달라질 수 있으므로 이름으로 다시 찾습니다)
- 원본 키맵: src/shared/lib/keymap/keymap.ts 97-243 APP_KEYMAP 41개, 포커스 조건 src/shared/lib/keymap/keymap-context.ts 28-29(editorTextFocus, terminalFocus). ⌘K 로 시작하는 chord 는 when '!terminalFocus'.
- native 키맵과 명령: native/taide-native-ui/src/keymap-defaults.json(43행 = 원본 41 + open-folder + settings.open), keybinding-commands.json(212행), command-registry.rs, keybinding-catalog.rs, keymap.rs, 앱 native/taide-native-app/src/shell_keymap.rs, command-dispatch.rs. 단축키 전수 검사는 앱 application-shortcut-audit-tests.rs, UI keymap-audit-tests.rs.
- untitled 탭: UI shell.rs 의 crate::intents::editor::Intent::NewUntitled { project, pane }(탭 막대 메뉴), 앱 domains/editor.rs 의 Command::NewUntitled·Command::OpenUntitled·Command::SaveUntitled. 원본 src/features/tab/tab-bar-menu-items.ts 44행(tab.newUntitledFile).
- 저장: 앱 domains/editor.rs 의 Command::Save { path, snapshot }, 저장 대화상자 file-dialogs.rs(rfd save_file 과 주입 포트). 원본 src/widgets/editor-pane/untitled-pane.tsx 122-124행 handleSaveAs, editor-pane.tsx 190-220행(사라진 원본의 초안을 다른 경로에 저장하면 그 경로를 자기 탭으로 엶).
- 탭 고정: UI commands.rs 의 ShellMutation::PinTab { tab, pinned }, shell.rs 의 탭 메뉴.
- 창: 새 보조 창은 shell_keymap.rs 의 WindowMove::NewWindow → TabWindowTarget::NewAuxiliary 와 명령 tab.moveToNewWindow, 창 닫기 요청 처리는 application.rs(close_requested, CancelClose)와 domains/shell.rs(보조 창의 close_requested), 전체 화면은 app-menu.rs 의 Standard::Fullscreen·app-menu-bar.rs 의 PredefinedMenuItem::fullscreen 과 zen.rs 의 Fullscreen.
- 줄 바꿈: crates/taide-model/src/settings.rs 의 editor_word_wrap, UI settings-code-controls.rs·presentation.rs, 문구 settings.editorWordWrap.
- Problems 패널: 앱 problems.rs(상태바 토글, 문구 problems.toggleAriaLabel), domains/editor.rs 의 problems_open(slot).
- 위치 이력: 원본 src/ 에 없습니다(navigationHistory, goBack, navigateBack 으로 찾아 0건). 위치 이동은 fix-desktop-4 가 정리한 '열고 이동' 경로(docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-navigation.md)를 씁니다.

## 공통 규칙(모든 묶음)
1. 더한 명령은 명령 팔레트와 키 바인딩 편집기에 행으로 보이고, 다시 지정·초기화·해제가 됩니다. fix-desktop-15 가 settings.open 에 쓴 방식(명령과 같은 id 의 키맵 항목이 기본 키)을 따릅니다.
2. 원본 대조 검사(command_registry는_원본_전체명령의_등록순서_메타데이터와_플랫폼등록을_보존한다 와 같은 종류)는 원본에서 온 부분이 그대로임을 계속 단언해야 합니다. 더한 명령은 원본 fixture 를 고쳐 끼워 넣지 말고, 따로 선언한 'native 추가' 목록과 정확히 일치함을 단언하는 방식으로 둡니다. 구조를 첫 묶음에서 정하고 뒤 묶음이 같은 구조에 더합니다.
3. 포커스 규칙은 결정 문서 표에 따로 적지 않은 한 quick-open 과 같습니다(when 없음). 따로 적은 것: 줄 바꿈 토글은 editorTextFocus, 뒤로·앞으로와 탭 고정 chord 는 '!terminalFocus', ⌘N·⇧⌘N 은 탐색기 포커스에서 탐색기의 새 파일·새 폴더가 그대로 먼저.
4. 키 겹침: 더하는 키마다 fix-desktop-15 의 소유자 검사(앱 키맵, 편집기 mac·win·linux 키, 키 바인딩 편집기 모든 행, 편집기 위젯 단축키, 터미널·탐색기·편집기 본문의 고정 키)로 소유자가 없음을 단언합니다. 겹치면 고치지 말고 멈춰 그 항목만 unresolved 에 적습니다(탐색기의 ⌘N·⇧⌘N 은 결정된 예외).
5. 다른 OS: ⌘ 는 mod 로 적어 Ctrl 이 됩니다. 치환 결과가 기존 키와 겹치는 두 항목(뒤로·앞으로의 Ctrl+- 는 font-size-down, 전체 화면의 Ctrl+F 는 find)은 키맵 형식이 OS 별 기본 키를 담을 수 있으면 VS Code 의 Windows 값(Alt+Left·Alt+Right, F11)을 쓰고, 담지 못하면 형식을 넓히지 말고 다른 OS 에서는 기본 키 없이 둡니다. 어느 쪽이든 세 OS 의 키 집합에서 겹침이 없음을 검사로 단언하고 QA 의 '원본과 다르게 둔 점'에 적습니다. 이 환경(mac)에서 실행하지 못한 것은 테스트 부채에 적습니다.
6. 문구: 뜻이 정확히 맞는 기존 카탈로그 키가 있으면 씁니다(후보: tab.newUntitledFile, tab.saveAsTitle, tab.moveToNewWindow, problems.toggleAriaLabel, settings.editorWordWrap, tab.pin·tab.unpin). 명령 제목으로 읽었을 때 뜻이 달라지면 새 키를 crates/taide-locale/resources/locales 의 en.json·ko.json·ja.json 세 파일에 같은 키로 더합니다(카탈로그 검사와 정렬 규칙을 따름). 새 키 목록을 QA 에 표로 적습니다.
7. 단축키 전수 검사(앱 단축키 × 포커스 조건)에 더한 행을 모두 넣습니다. 검사 자료에서 빠진 행이 있으면 실패하게 되어 있는지 확인합니다.
8. 기능표: 영역 commands-ui 의 마지막 행 뒤에 새 행을 더합니다(지금 마지막은 commands-ui-104. 묶음 지시가 번호를 줍니다). 원본 근거 칸은 '원본에 없음, 2026-12-16 사용자 지시(docs/acknowledge/2026-12-16-native-shortcut-new-commands.md)'. 상단 합계 표와 머리말은 건드리지 않습니다(메인이 병합 때 고칩니다). 실제 키 입력은 사용자 실기로만 확인되므로 자동 검사가 명령 실행 경로와 키 판정을 모두 단언할 때만 complete 로 적고, 아니면 partial 로 적습니다.
9. 기존 검사가 '이 키는 아무 일도 하지 않는다'를 고정하고 있으면(예: 실제_app_편집기_본문의_cmd_n은_원본처럼_새_untitled_탭을_만들지_않는다) 새 결정에 맞게 고치고, 고친 검사와 이유를 QA 의 '기존 검사를 바꾼 이유'에 적습니다.

## 경계
- fix-desktop-16·17·18 은 이미 병합돼 이 lane 의 기준에 들어 있습니다. 16 은 우클릭 메뉴를 공용 ui_menu 경로로 모으고 분할선의 색·초점 규칙을 바꿨으며 단축키 전수 검사를 넓혔습니다. 17 은 problems.rs 의 머리 줄, file-loading.rs 의 누락 초안 띠, 설정 화면 여러 곳, breadcrumbs 의 스크롤 막대를 고쳤습니다. 이 lane 은 그 동작과 검사를 바꾸지 않고, 그 파일들에는 명령 실행에 필요한 최소 변경만 합니다.
- 같은 시간에 fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사를 고칩니다(application-typescript-tests.rs, application-colors-tests.rs, application-git-diff-tests.rs, application-minimap-tests.rs, application-settings-editor-display-tests.rs, application-unicode-links-tests.rs, editor-typescript*.rs 와 startup·settings_plugins·json·terminal_agent·git_graph·git_changes·inlay_hints 검사 파일). 이 lane 은 그 파일들을 고치지 않고 새 단언은 새 검사 파일에 둡니다. 줄 바꿈 설정의 기존 검사가 application-settings-editor-display-tests.rs 에 있더라도 그 파일은 읽기만 합니다. 그 파일들의 검사 도우미를 새로 가져다 쓸 때는 서명이 바뀔 수 있으므로 가져오는 도우미 목록을 QA 에 적습니다.
- 부하에서 흔들린 적이 있는 기존 검사: auxiliary_window_tests 의 보조 창 theme preview 검사가 필터 실행에서 10초 시간 초과로 실패하고 단독 재실행에서는 통과한 기록이 있습니다(fix-desktop-16 cursors-keys QA 11절). 이 lane 의 실행에서 같은 실패가 나오면 고치지 말고, 단독 재실행 결과와 이 lane 의 변경이 원인이 아닌 근거를 unresolved 에 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 새 의존이나 feature 가 꼭 필요하면 구현하지 말고 needsUserDecision 에 적습니다. 루트 workspace 의 crate 는 --manifest-path <worktree>/Cargo.toml -p <crate> 로 부릅니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 이 lane 은 사용자 지시로 원본에 없는 명령과 단축키를 더합니다. '새 기능·디자인 추가 금지'는 결정 문서의 표가 정한 범위에는 적용하지 않고, 그 밖의 새 기능·새 화면·새 문구에는 그대로 적용합니다. 공용 crate 가운데 crates/taide-locale 의 문구 카탈로그(en, ko, ja)에 새 키를 더할 수 있습니다. 그 밖의 crates/ 와 src-tauri, src/ 는 고치지 않습니다(꼭 필요하면 구현하지 말고 unresolved 에 적습니다). 생성 바인딩 src/shared/api/bindings.ts 가 바뀌면 안 됩니다(바뀌었다면 범위를 벗어난 것이므로 되돌립니다). 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다. 저장 대화상자와 창 닫기·전체 화면은 실제 OS 대화상자나 실제 창을 띄우지 않고 기존 주입 포트와 viewport 명령 관찰로 검사합니다.

# 이번 묶음 (fix-desktop-19 3/4: windows-tabs)
대상 ID: k19-new-window, k19-close-window, k19-toggle-full-screen, k19-toggle-pin
창과 탭 명령 네 개를 넣습니다. 앞 묶음들의 QA 와 구조를 먼저 읽습니다.

k19-new-window: 기존 명령 tab.moveToNewWindow 에 기본 키 ⇧⌘N(mod+shift+n)을 줍니다(새 명령을 만들지 않음). 활성 탭을 새 보조 창으로 옮기는 기존 동작 그대로입니다. 탐색기에 포커스가 있으면 지금처럼 탐색기의 새 폴더(탐색기 ⇧⌘N)가 실행됩니다. 활성 탭이 없거나 옮길 수 없는 탭이면 팔레트에서 그 명령을 실행했을 때와 같은 결과입니다. 보조 창에 포커스가 있을 때의 동작도 팔레트 실행과 같게 둡니다. 검사: 편집기 포커스에서 키 → 활성 탭이 새 보조 창으로 감(기존 명령의 검사와 같은 단언), 탐색기 포커스에서 키 → 새 폴더 입력이 시작되고 탭은 옮겨지지 않음, 키 바인딩 편집기와 팔레트의 그 행에 ⇧⌘N 배지.
k19-close-window: 명령 window.close, 기본 키 ⇧⌘W(mod+shift+w). 포커스된 창에 닫기 요청을 보냅니다. 창의 닫기 버튼을 눌렀을 때와 같은 경로여야 하므로 닫기 처리를 새로 만들지 않고 그 viewport 에 egui::ViewportCommand::Close 를 보내 기존 close_requested 처리(main 창: 저장하지 않은 변경 확인과 종료 절차, 보조 창: 기존 닫기 처리)가 돌게 합니다. 검사: main 창 포커스에서 키 → main viewport 에 Close 명령이 한 번 가고 기존 종료 확인 흐름이 시작됨(저장하지 않은 변경이 있으면 닫기 대화상자), 보조 창 포커스에서 키 → 그 보조 창만 닫기 처리되고 main 은 그대로, ⌘W(탭 닫기)의 동작은 바뀌지 않음.
k19-toggle-full-screen: 명령 window.toggleFullScreen, mac 기본 키 ⌃⌘F(ctrl+mod+f. 다른 OS 는 공통 규칙 5). 포커스된 창의 전체 화면을 켜고 끕니다. 먼저 앱 메뉴의 표준 전체 화면 항목(app-menu-bar.rs 의 PredefinedMenuItem::fullscreen)이 mac 에서 이미 ⌃⌘F 가속키를 갖는지 메뉴 라이브러리(native/vendor 또는 cargo registry 의 muda 소스)에서 확인합니다. 이미 갖고 있으면 키 한 번에 메뉴와 앱 키맵이 둘 다 실행돼 전체 화면이 두 번 바뀌지 않게 합니다(어느 쪽이 받는지 정하고 다른 쪽이 같은 키 입력에 실행되지 않음을 검사로 단언. 사용자가 키 바인딩 편집기에서 키를 바꾸거나 해제하면 메뉴 쪽 가속키와 어긋나는지도 판정해 QA 에 적음). Zen 모드의 전체 화면 연동(zen.rs: Zen 진입 때 전체 화면으로 가고 나올 때 진입 전 상태로 복원)과 어긋나지 않아야 합니다. 검사: 명령 → 그 viewport 에 Fullscreen(true) 한 번, 다시 → Fullscreen(false), Zen 진입 전에 명령으로 전체 화면을 켠 경우 Zen 을 나와도 전체 화면이 유지됨, Zen 안에서 명령으로 전체 화면을 끈 뒤 Zen 을 나왔을 때의 상태는 OS 의 초록 버튼으로 같은 일을 했을 때와 같음(zen.rs 의 기존 규칙을 따름).
k19-toggle-pin: 명령 tab.togglePin, 기본 키 ⌘K ⇧Enter(chord: 첫 키 mod+k, 둘째 키 shift+Enter), when '!terminalFocus'(⌘K 로 시작하는 기존 chord 들과 같음. VS Code 의 Pin Editor 기본 키). 포커스된 pane 의 활성 탭의 고정을 켜고 끕니다(탭 메뉴의 Pin·Unpin 과 같은 ShellMutation::PinTab { tab, pinned }). 활성 탭이 없으면 아무 일도 하지 않습니다. 둘째 키 shift+Enter 가 ⌘K 로 시작하는 기존 chord 의 둘째 키(⌘S, Z, 화살표 등)나 편집기의 ⌘K chord(예: ⌘K ⌘, 접기)와 겹치지 않음을 단언합니다. 검사: 키 → 활성 탭이 고정되고 탭 줄에서 고정 탭 자리로 감(메뉴의 Pin 과 같은 결과), 다시 키 → 해제, 터미널 포커스에서는 ⌘K 가 터미널의 지우기로 감(기존 동작), chord 대기 표시(상태바의 chord 상태)가 다른 ⌘K chord 와 같게 보임.

완료 조건: 실패 검사 → 통과 기록, 고치기 전후 통과 수. UI check·전체 검사(-- --skip snippet_ --skip 설치된_monaco), 앱 check(기본과 --features inspection), 앱 lib 의 keymap·commands·shortcut_audit·auxiliary·zen·close·tab·app_menu 필터(-- --test-threads=2), UI·앱 clippy -D warnings, fmt --check 종료 코드 0. 기능표에 commands-ui-111(새 창), commands-ui-112(창 닫기), commands-ui-113(전체 화면), commands-ui-114(탭 고정) 행을 더합니다.
QA 문서: docs/quality-assurance/2026-12-16-native-lane-fix-desktop-19-windows-tabs.md(명령별 판정 표, 전체 화면 메뉴 가속키 확인 결과, 원본과 다르게 둔 점, 사용자 실기 항목)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/quality-assurance/2026-12-16-native-lane-fix-desktop-19-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-16)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "windows-tabs" 입니다.
````

## 4단계: impl:fix-desktop-19:navigation (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-19" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 (브랜치 lane/fix-desktop-19) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19 만 씁니다.
- 다른 lane(fix-desktop-11)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/HANDOFF.md 는 읽지 않습니다.
# 저가 모델 구간 수정 lane 의 공통 배경 (2026-12-13, 아래 경로는 이 lane worktree 기준 상대 경로)

2026-12-04 이후 저가 모델이 구현한 구간(62694902..3b5fdeef)을 2026-12-13 에 독립 검토했고, finding 192건 중 confirmed 180건과 uncertain 7건이 나왔습니다. 이 lane 은 그 결함을 고칩니다. 새 기능을 만들지 않습니다.

- 검토 요약: docs/quality-assurance/2026-12-13-native-cheap-model-range-review.md
- 이 묶음이 고칠 finding 의 전문(인용 코드, 실패 시나리오, 수정 제안, 확인 명령, 반증 검증 사유): 묶음 지시에 적힌 docs/utils/2026-12-13-native-fix-lanes/findings/<lane>-<묶음>.md. 이 파일을 처음에 끝까지 읽습니다.
- 사용자 결정: docs/acknowledge/2026-12-13-native-review-session-instructions.md ("확인된 결함 모두 수정")
- 원격 브라우저 클라이언트 사양: docs/research/2026-12-03-native-remote-web-unfreeze-spec.md. 원격에서 숨기거나 막는 범위는 1.4·1.5절입니다.

## finding 하나를 다루는 순서

1. 인용된 파일과 줄을 직접 읽어 결함이 지금 코드에 그대로 있는지 확인합니다. 줄 번호는 검토 시점(3b5fdeef) 기준이므로 앞 묶음의 수정으로 밀렸을 수 있습니다.
2. 원본 동작을 확인합니다. 원본 TS 는 src/, 서버 쪽 계약은 native/taide-native-app/src/remote-\*.rs 와 crates/ 입니다. finding 의 수정 제안은 제안일 뿐이고, 원본과 다르면 원본을 따릅니다.
3. 결함이 맞으면 실패하는 검사를 먼저 쓰고 실제로 실행해 실패를 확인한 뒤 고칩니다. 실패 출력과 통과 출력을 QA 문서에 적습니다.
4. 확인해 보니 결함이 아니면 고치지 않습니다. idStatus 의 status 를 "refuted"로 적고 remaining 에 읽은 파일과 줄을 근거로 적습니다.
5. uncertain 으로 표시된 finding 은 검사를 써서 판정합니다. 결함이면 고치고, 아니면 그 검사를 남기고 "refuted"로 적습니다.
6. overclaim finding 은 QA 문서와 기능표의 해당 문장·행을 실제 코드와 검사에 맞게 고칩니다. 코드를 고쳐 주장이 참이 됐으면 근거(검사 이름과 통과 수)를 붙입니다.

idStatus 의 id 는 finding id(예: base-protocol-1)를 그대로 쓰고, status 는 fixed, refuted, partial, deferred 중 하나입니다. partial 과 deferred 는 remaining 에 남은 것과 이유를 정확히 적습니다. 같은 결함을 가리키는 중복 finding 은 각각 id 를 따로 적되 같은 수정으로 닫습니다.

## 검사 원칙 (이번 검토에서 기존 검사가 결함을 못 잡은 이유를 반복하지 않기 위한 것)

- 서버가 보내는 값을 넣는 검사는 서버 코드가 실제로 만드는 형태를 씁니다. 서버 쪽 직렬화 코드나 taide_model 타입에서 형태를 확인하고, 가능하면 그 타입을 직렬화해서 fixture 를 만듭니다. 손으로 지어낸 JSON 을 쓰지 않습니다.
- 클라이언트가 보내는 인자를 단언하는 검사는 서버 DTO 로 역직렬화되는지까지 확인합니다. 구현이 만든 문자열을 기대값으로 복사하지 않습니다.
- 배선 결함을 잡으려면 진입 경로를 지나야 합니다. 원격은 BrowserShell::poll → BrowserWorkbench::poll → BrowserEditor::poll → 영역 상태, 데스크톱은 실제 App 경로입니다. 상태 함수만 직접 부르는 검사는 보조로만 씁니다.
- 검사 이름이 말하는 동작을 실제로 단언합니다. 이름이 실패 경로면 실패 경로를 지납니다.
- 제한 시간 늘리기, 재시도, sleep 으로 맞추기, #[allow]·#[expect]·#[ignore], cfg 로 끄기, 단언 삭제를 쓰지 않습니다.

## 규칙

- 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만 씁니다. 원본 결함은 재현하지 않고 근거를 QA 에 적습니다.
- 이 묶음의 finding 을 고치는 데 필요한 변경만 합니다. 묶음 지시의 "이 lane 이 고치는 파일" 밖의 파일은 꼭 필요한 최소 변경만 하고 QA 에 사유를 적습니다. 다른 lane 이 같은 시간에 다른 파일을 고치고 있습니다.
- 데스크톱 동작을 바꾸지 않습니다. UI crate 나 앱 crate 를 고치면 고치기 전 통과 수를 먼저 기록하고, 고친 뒤 데스크톱 쪽 검사(UI crate 전체, 해당 앱 lib 필터)가 같은 수 이상으로 통과해야 합니다.
- Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 새 의존이나 feature 가 꼭 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). 의미 있는 리터럴은 상수로 둡니다.
- 네트워크, GUI 실행, 브라우저 실행, 실제 사용자 데이터·Keychain·휴지통을 쓰지 않습니다. .env·secrets/·키 파일을 읽거나 쓰거나 출력하지 않습니다.
- 브라우저에서만 확인되는 것은 자동 검사로 대신했다고 쓰지 않고 QA 문서에 실기 항목(조작, 기대 결과, 근거)으로 적습니다.
- 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다. 한 묶음에서 다 못 하면 컴파일과 기존 검사가 통과하는 상태로 마무리하고 남은 finding 을 unresolved 에 id 와 함께 적습니다.
- 결과는 묶음마다 QA 문서 docs/quality-assurance/<날짜>-native-lane-<lane>-<묶음키>.md 에 씁니다: finding 별 판정 표(id, 판정, 고친 파일, 검사 이름), 원본 근거, 실패 검사 → 통과 기록, 원본과 다르게 둔 점, 사용자 실기 항목, 테스트 부채.
- 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md)는 이번 묶음이 근거를 바꾼 행만 고칩니다. 상단 합계 표는 건드리지 않습니다.

# 이 lane(fix-desktop-19)의 범위
사용자가 2026-12-16 에 고른 단축키 11개를 새 명령과 함께 더합니다. 근거와 메인 채택 결정은 docs/acknowledge/2026-12-16-native-shortcut-new-commands.md 에 있고 이 문서가 정본입니다. 먼저 끝까지 읽습니다. 표의 '동작'과 '이유' 칸은 메인 채택 결정이므로 다시 판단하지 않고 그대로 구현합니다. 표의 명령 id 는 제안이고, 명령 등록부의 기존 관례와 어긋나면 관례에 맞춰 확정한 뒤 QA 에 적습니다.

출발점은 fix-desktop-15 의 QA 두 개입니다: docs/quality-assurance/2026-12-15-native-lane-fix-desktop-15-additions.md(2절 원본 근거, 3절 ⌘O·⌘, 를 더한 방법, 4절 후보 판정 조건, 5절 원본과 다르게 둔 점)와 2026-12-15-native-lane-fix-desktop-15-audit.md(단축키 전수 검사의 구조, 8절). fix-desktop-16 의 cursors-keys QA(docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-cursors-keys.md)도 함께 읽습니다. 그 lane 이 단축키 전수 검사에 보조 창 편집기 포커스 열(43행)을 더했으므로 이 lane 이 더하는 행은 그 열에도 들어가야 합니다. 그 QA 9절의 테스트 부채 둘은 이 lane 에서도 그대로입니다: 보조 창에서 편집기 밖에 초점이 있을 때의 열은 하네스가 보조 창 초점을 비울 수 없어 없고, 기존 보조 창 검사 도우미 main_unfocused_step 은 메인 창 입력의 viewports 를 비워 둡니다(이 도우미로 보조 창 chord 를 단언하면 실제 앱과 다르게 실패할 수 있으므로, fix-desktop-16 이 전수 검사에서 쓴 방식을 따릅니다).

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표의 기존 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 결정 문서와 위 QA 를 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다.

## 조사로 확인한 위치(커밋 a3b0430c 기준. 줄 번호는 병합으로 달라질 수 있으므로 이름으로 다시 찾습니다)
- 원본 키맵: src/shared/lib/keymap/keymap.ts 97-243 APP_KEYMAP 41개, 포커스 조건 src/shared/lib/keymap/keymap-context.ts 28-29(editorTextFocus, terminalFocus). ⌘K 로 시작하는 chord 는 when '!terminalFocus'.
- native 키맵과 명령: native/taide-native-ui/src/keymap-defaults.json(43행 = 원본 41 + open-folder + settings.open), keybinding-commands.json(212행), command-registry.rs, keybinding-catalog.rs, keymap.rs, 앱 native/taide-native-app/src/shell_keymap.rs, command-dispatch.rs. 단축키 전수 검사는 앱 application-shortcut-audit-tests.rs, UI keymap-audit-tests.rs.
- untitled 탭: UI shell.rs 의 crate::intents::editor::Intent::NewUntitled { project, pane }(탭 막대 메뉴), 앱 domains/editor.rs 의 Command::NewUntitled·Command::OpenUntitled·Command::SaveUntitled. 원본 src/features/tab/tab-bar-menu-items.ts 44행(tab.newUntitledFile).
- 저장: 앱 domains/editor.rs 의 Command::Save { path, snapshot }, 저장 대화상자 file-dialogs.rs(rfd save_file 과 주입 포트). 원본 src/widgets/editor-pane/untitled-pane.tsx 122-124행 handleSaveAs, editor-pane.tsx 190-220행(사라진 원본의 초안을 다른 경로에 저장하면 그 경로를 자기 탭으로 엶).
- 탭 고정: UI commands.rs 의 ShellMutation::PinTab { tab, pinned }, shell.rs 의 탭 메뉴.
- 창: 새 보조 창은 shell_keymap.rs 의 WindowMove::NewWindow → TabWindowTarget::NewAuxiliary 와 명령 tab.moveToNewWindow, 창 닫기 요청 처리는 application.rs(close_requested, CancelClose)와 domains/shell.rs(보조 창의 close_requested), 전체 화면은 app-menu.rs 의 Standard::Fullscreen·app-menu-bar.rs 의 PredefinedMenuItem::fullscreen 과 zen.rs 의 Fullscreen.
- 줄 바꿈: crates/taide-model/src/settings.rs 의 editor_word_wrap, UI settings-code-controls.rs·presentation.rs, 문구 settings.editorWordWrap.
- Problems 패널: 앱 problems.rs(상태바 토글, 문구 problems.toggleAriaLabel), domains/editor.rs 의 problems_open(slot).
- 위치 이력: 원본 src/ 에 없습니다(navigationHistory, goBack, navigateBack 으로 찾아 0건). 위치 이동은 fix-desktop-4 가 정리한 '열고 이동' 경로(docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-navigation.md)를 씁니다.

## 공통 규칙(모든 묶음)
1. 더한 명령은 명령 팔레트와 키 바인딩 편집기에 행으로 보이고, 다시 지정·초기화·해제가 됩니다. fix-desktop-15 가 settings.open 에 쓴 방식(명령과 같은 id 의 키맵 항목이 기본 키)을 따릅니다.
2. 원본 대조 검사(command_registry는_원본_전체명령의_등록순서_메타데이터와_플랫폼등록을_보존한다 와 같은 종류)는 원본에서 온 부분이 그대로임을 계속 단언해야 합니다. 더한 명령은 원본 fixture 를 고쳐 끼워 넣지 말고, 따로 선언한 'native 추가' 목록과 정확히 일치함을 단언하는 방식으로 둡니다. 구조를 첫 묶음에서 정하고 뒤 묶음이 같은 구조에 더합니다.
3. 포커스 규칙은 결정 문서 표에 따로 적지 않은 한 quick-open 과 같습니다(when 없음). 따로 적은 것: 줄 바꿈 토글은 editorTextFocus, 뒤로·앞으로와 탭 고정 chord 는 '!terminalFocus', ⌘N·⇧⌘N 은 탐색기 포커스에서 탐색기의 새 파일·새 폴더가 그대로 먼저.
4. 키 겹침: 더하는 키마다 fix-desktop-15 의 소유자 검사(앱 키맵, 편집기 mac·win·linux 키, 키 바인딩 편집기 모든 행, 편집기 위젯 단축키, 터미널·탐색기·편집기 본문의 고정 키)로 소유자가 없음을 단언합니다. 겹치면 고치지 말고 멈춰 그 항목만 unresolved 에 적습니다(탐색기의 ⌘N·⇧⌘N 은 결정된 예외).
5. 다른 OS: ⌘ 는 mod 로 적어 Ctrl 이 됩니다. 치환 결과가 기존 키와 겹치는 두 항목(뒤로·앞으로의 Ctrl+- 는 font-size-down, 전체 화면의 Ctrl+F 는 find)은 키맵 형식이 OS 별 기본 키를 담을 수 있으면 VS Code 의 Windows 값(Alt+Left·Alt+Right, F11)을 쓰고, 담지 못하면 형식을 넓히지 말고 다른 OS 에서는 기본 키 없이 둡니다. 어느 쪽이든 세 OS 의 키 집합에서 겹침이 없음을 검사로 단언하고 QA 의 '원본과 다르게 둔 점'에 적습니다. 이 환경(mac)에서 실행하지 못한 것은 테스트 부채에 적습니다.
6. 문구: 뜻이 정확히 맞는 기존 카탈로그 키가 있으면 씁니다(후보: tab.newUntitledFile, tab.saveAsTitle, tab.moveToNewWindow, problems.toggleAriaLabel, settings.editorWordWrap, tab.pin·tab.unpin). 명령 제목으로 읽었을 때 뜻이 달라지면 새 키를 crates/taide-locale/resources/locales 의 en.json·ko.json·ja.json 세 파일에 같은 키로 더합니다(카탈로그 검사와 정렬 규칙을 따름). 새 키 목록을 QA 에 표로 적습니다.
7. 단축키 전수 검사(앱 단축키 × 포커스 조건)에 더한 행을 모두 넣습니다. 검사 자료에서 빠진 행이 있으면 실패하게 되어 있는지 확인합니다.
8. 기능표: 영역 commands-ui 의 마지막 행 뒤에 새 행을 더합니다(지금 마지막은 commands-ui-104. 묶음 지시가 번호를 줍니다). 원본 근거 칸은 '원본에 없음, 2026-12-16 사용자 지시(docs/acknowledge/2026-12-16-native-shortcut-new-commands.md)'. 상단 합계 표와 머리말은 건드리지 않습니다(메인이 병합 때 고칩니다). 실제 키 입력은 사용자 실기로만 확인되므로 자동 검사가 명령 실행 경로와 키 판정을 모두 단언할 때만 complete 로 적고, 아니면 partial 로 적습니다.
9. 기존 검사가 '이 키는 아무 일도 하지 않는다'를 고정하고 있으면(예: 실제_app_편집기_본문의_cmd_n은_원본처럼_새_untitled_탭을_만들지_않는다) 새 결정에 맞게 고치고, 고친 검사와 이유를 QA 의 '기존 검사를 바꾼 이유'에 적습니다.

## 경계
- fix-desktop-16·17·18 은 이미 병합돼 이 lane 의 기준에 들어 있습니다. 16 은 우클릭 메뉴를 공용 ui_menu 경로로 모으고 분할선의 색·초점 규칙을 바꿨으며 단축키 전수 검사를 넓혔습니다. 17 은 problems.rs 의 머리 줄, file-loading.rs 의 누락 초안 띠, 설정 화면 여러 곳, breadcrumbs 의 스크롤 막대를 고쳤습니다. 이 lane 은 그 동작과 검사를 바꾸지 않고, 그 파일들에는 명령 실행에 필요한 최소 변경만 합니다.
- 같은 시간에 fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사를 고칩니다(application-typescript-tests.rs, application-colors-tests.rs, application-git-diff-tests.rs, application-minimap-tests.rs, application-settings-editor-display-tests.rs, application-unicode-links-tests.rs, editor-typescript*.rs 와 startup·settings_plugins·json·terminal_agent·git_graph·git_changes·inlay_hints 검사 파일). 이 lane 은 그 파일들을 고치지 않고 새 단언은 새 검사 파일에 둡니다. 줄 바꿈 설정의 기존 검사가 application-settings-editor-display-tests.rs 에 있더라도 그 파일은 읽기만 합니다. 그 파일들의 검사 도우미를 새로 가져다 쓸 때는 서명이 바뀔 수 있으므로 가져오는 도우미 목록을 QA 에 적습니다.
- 부하에서 흔들린 적이 있는 기존 검사: auxiliary_window_tests 의 보조 창 theme preview 검사가 필터 실행에서 10초 시간 초과로 실패하고 단독 재실행에서는 통과한 기록이 있습니다(fix-desktop-16 cursors-keys QA 11절). 이 lane 의 실행에서 같은 실패가 나오면 고치지 말고, 단독 재실행 결과와 이 lane 의 변경이 원인이 아닌 근거를 unresolved 에 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 새 의존이나 feature 가 꼭 필요하면 구현하지 말고 needsUserDecision 에 적습니다. 루트 workspace 의 crate 는 --manifest-path <worktree>/Cargo.toml -p <crate> 로 부릅니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 이 lane 은 사용자 지시로 원본에 없는 명령과 단축키를 더합니다. '새 기능·디자인 추가 금지'는 결정 문서의 표가 정한 범위에는 적용하지 않고, 그 밖의 새 기능·새 화면·새 문구에는 그대로 적용합니다. 공용 crate 가운데 crates/taide-locale 의 문구 카탈로그(en, ko, ja)에 새 키를 더할 수 있습니다. 그 밖의 crates/ 와 src-tauri, src/ 는 고치지 않습니다(꼭 필요하면 구현하지 말고 unresolved 에 적습니다). 생성 바인딩 src/shared/api/bindings.ts 가 바뀌면 안 됩니다(바뀌었다면 범위를 벗어난 것이므로 되돌립니다). 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다. 저장 대화상자와 창 닫기·전체 화면은 실제 OS 대화상자나 실제 창을 띄우지 않고 기존 주입 포트와 viewport 명령 관찰로 검사합니다.

# 이번 묶음 (fix-desktop-19 4/4: navigation)
대상 ID: k19-navigation-history, k19-navigation-back, k19-navigation-forward
위치 이력과 뒤로·앞으로 명령을 넣습니다. 원본에 없는 새 기능이므로 아래 규칙이 사양의 전부입니다. 규칙에 없는 것을 더하지 않습니다(마우스 뒤로·앞으로 버튼, 이력 목록 화면, 재시작 뒤 복원은 범위 밖). 앞 묶음들의 QA 와 fix-desktop-4 의 navigation QA 를 먼저 읽습니다.

k19-navigation-history(사양, VS Code 의 Go Back·Go Forward 규칙을 줄여 옮긴 메인 채택 결정):
- 범위: OS 창마다 이력 하나(main 창 하나, 보조 창마다 하나). 창이 닫히면 그 이력은 버립니다. 재시작 뒤에는 남지 않습니다(저장하지 않음).
- 항목: 프로젝트, 파일 경로, 커서 위치(줄, 열). 코드 편집기로 연 파일 탭만 기록합니다(untitled, 터미널, 미리보기, 설정, diff 는 기록하지 않음).
- 기록 시점: (가) 그 창의 활성 탭이 다른 코드 파일 탭으로 바뀔 때(떠나는 탭의 마지막 커서 위치와 새 탭의 위치), (나) 위치 이동 요청이 커서를 옮길 때(정의·형식 정의·구현·참조로 이동, peek 에서 열기, 문서 심볼·outline·breadcrumb, workspace symbol, 줄 이동, Problems 항목, 검색 결과, 문서 링크, F8 같은 진단 이동: fix-desktop-4 가 정리한 열고 이동 경로와 같은 파일 안의 위치 이동 경로), (다) 같은 파일에서 사용자의 클릭이나 커서 명령으로 커서가 마지막 기록 위치에서 10줄 넘게 떨어질 때. 글자 입력으로 생기는 커서 이동은 새 항목을 만들지 않고 현재 항목의 위치만 고칩니다. 연속한 같은 위치(같은 파일, 같은 줄)는 한 번만 기록합니다.
- 크기: 50개. 넘으면 가장 오래된 것부터 버립니다. 상수로 둡니다.
- 이동: 뒤로는 현재 항목의 앞 항목으로, 앞으로는 다음 항목으로 갑니다. 이동은 열고 이동 경로로 실행합니다(닫힌 탭이면 다시 엶, 그 창의 포커스된 pane 에). 이력 이동 자체는 새 항목을 만들지 않습니다. 이력 중간에서 새 위치가 기록되면 그 뒤의 앞으로 항목들은 버립니다.
- 없는 대상: 대상 파일이 없어졌거나 프로젝트가 닫혔으면 그 항목을 이력에서 빼고 같은 방향의 다음 항목으로 갑니다. 오류 toast 를 띄우지 않습니다. 갈 항목이 없으면 아무 일도 하지 않습니다.
- 구조: 이력은 화면과 분리된 작은 상태 모듈 하나에 두고(기록, 뒤로, 앞으로, 항목 제거가 순수 함수 수준으로 검사 가능하게), 기록 시점의 호출은 기존 이동 경로의 한 곳씩에서만 합니다(같은 판정을 여러 곳에 복사하지 않음). 뒤에 마우스 버튼이나 이력 목록을 더할 수 있게 이동 요청을 명령과 분리합니다.
k19-navigation-back: 명령 navigation.back, mac 기본 키 ⌃-(ctrl+-), when '!terminalFocus'. 다른 OS 는 공통 규칙 5.
k19-navigation-forward: 명령 navigation.forward, mac 기본 키 ⌃⇧-(ctrl+shift+-), when '!terminalFocus'. 다른 OS 는 공통 규칙 5.
⌃- 가 mac 에서 font-size-down(⌘-)과 수식 키가 달라 겹치지 않음을 소유자 검사로 단언합니다. 편집기 mac 키 가운데 ⌃- 나 ⌃⇧- 를 쓰는 행이 있는지도 같은 검사로 확인합니다.

검사(상태 모듈의 단위 검사와 실제 App 경로 검사 둘 다): 파일 A 10행 → 정의로 이동(파일 B) → 뒤로 = A 10행, 앞으로 = B 의 정의 위치 / 탭 A·B·C 를 차례로 활성화 → 뒤로 두 번 = A, 앞으로 = B / 뒤로 간 뒤 새 이동 → 앞으로 항목이 사라짐 / 같은 파일에서 10줄 이하 이동은 기록 없음, 11줄 이동은 기록 / 글자 입력은 기록 없음 / 51번째 기록에서 첫 항목이 사라짐 / B 탭을 닫고 뒤로 → B 가 다시 열림 / 파일을 지운 뒤 뒤로 → 그 항목을 건너뛰고 오류 toast 없음 / 프로젝트를 닫은 뒤 → 그 프로젝트 항목을 건너뜀 / 보조 창의 이력은 main 과 따로 / 터미널 포커스에서 ⌃- 는 터미널로 감(명령 실행 없음) / 이력이 비었을 때 두 명령 모두 무동작.

완료 조건: 실패 검사 → 통과 기록, 고치기 전후 통과 수. UI check·전체 검사(-- --skip snippet_ --skip 설치된_monaco), 앱 check(기본과 --features inspection), 앱 lib 의 keymap·commands·shortcut_audit·navigation·open_and_go·auxiliary·tab 필터(-- --test-threads=2), UI·앱 clippy -D warnings, fmt --check 종료 코드 0. 기능표에 commands-ui-115(뒤로·앞으로와 위치 이력) 행을 더합니다.
QA 문서: docs/quality-assurance/2026-12-16-native-lane-fix-desktop-19-navigation.md(사양 표와 구현 위치, 기록 시점별 호출 위치 표, 판정 표, 원본과 다르게 둔 점, 사용자 실기 항목, 테스트 부채)
실행 순서: 1) git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 status 로 미커밋 변경 확인(앞 묶음 작업자의 변경이면 유지하고 이어서 작업) 2) 기능표에서 대상 행의 현재 판정·잔여를 읽고, 영역 문서의 대상 행 절을 읽음 3) 실패 테스트 → 구현 → 검증 4) QA·대응표·영역 문서 갱신 후 반환.

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/quality-assurance/2026-12-16-native-lane-fix-desktop-19-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-16)" 한 줄로 현재 상태를 덧붙입니다.

QA 묶음키는 "navigation" 입니다.
````

## 5단계: review:fix-desktop-19 (모델 sonnet, effort xhigh)

````text
당신은 TAIDE Rust-native 전환 "fix-desktop-19" lane 의 읽기 전용 리뷰어입니다. 한국어. 파일 수정·git 상태 변경·cargo 실행 금지(Read·Grep·Glob 과 git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 diff/show/log/status 한 줄 명령만).
대상: worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 의 기준 커밋 a9e6a314 대비 전체 변경(git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 diff a9e6a314 --stat, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 status 의 새 파일). 기준 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/03-architecture.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/04-rules-and-conventions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/06-decisions.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/30-pending-permissions.md.
lane 지시(메인 채택 결정 포함): # 저가 모델 구간 수정 lane 의 공통 배경 (2026-12-13, 아래 경로는 이 lane worktree 기준 상대 경로)

2026-12-04 이후 저가 모델이 구현한 구간(62694902..3b5fdeef)을 2026-12-13 에 독립 검토했고, finding 192건 중 confirmed 180건과 uncertain 7건이 나왔습니다. 이 lane 은 그 결함을 고칩니다. 새 기능을 만들지 않습니다.

- 검토 요약: docs/quality-assurance/2026-12-13-native-cheap-model-range-review.md
- 이 묶음이 고칠 finding 의 전문(인용 코드, 실패 시나리오, 수정 제안, 확인 명령, 반증 검증 사유): 묶음 지시에 적힌 docs/utils/2026-12-13-native-fix-lanes/findings/<lane>-<묶음>.md. 이 파일을 처음에 끝까지 읽습니다.
- 사용자 결정: docs/acknowledge/2026-12-13-native-review-session-instructions.md ("확인된 결함 모두 수정")
- 원격 브라우저 클라이언트 사양: docs/research/2026-12-03-native-remote-web-unfreeze-spec.md. 원격에서 숨기거나 막는 범위는 1.4·1.5절입니다.

## finding 하나를 다루는 순서

1. 인용된 파일과 줄을 직접 읽어 결함이 지금 코드에 그대로 있는지 확인합니다. 줄 번호는 검토 시점(3b5fdeef) 기준이므로 앞 묶음의 수정으로 밀렸을 수 있습니다.
2. 원본 동작을 확인합니다. 원본 TS 는 src/, 서버 쪽 계약은 native/taide-native-app/src/remote-\*.rs 와 crates/ 입니다. finding 의 수정 제안은 제안일 뿐이고, 원본과 다르면 원본을 따릅니다.
3. 결함이 맞으면 실패하는 검사를 먼저 쓰고 실제로 실행해 실패를 확인한 뒤 고칩니다. 실패 출력과 통과 출력을 QA 문서에 적습니다.
4. 확인해 보니 결함이 아니면 고치지 않습니다. idStatus 의 status 를 "refuted"로 적고 remaining 에 읽은 파일과 줄을 근거로 적습니다.
5. uncertain 으로 표시된 finding 은 검사를 써서 판정합니다. 결함이면 고치고, 아니면 그 검사를 남기고 "refuted"로 적습니다.
6. overclaim finding 은 QA 문서와 기능표의 해당 문장·행을 실제 코드와 검사에 맞게 고칩니다. 코드를 고쳐 주장이 참이 됐으면 근거(검사 이름과 통과 수)를 붙입니다.

idStatus 의 id 는 finding id(예: base-protocol-1)를 그대로 쓰고, status 는 fixed, refuted, partial, deferred 중 하나입니다. partial 과 deferred 는 remaining 에 남은 것과 이유를 정확히 적습니다. 같은 결함을 가리키는 중복 finding 은 각각 id 를 따로 적되 같은 수정으로 닫습니다.

## 검사 원칙 (이번 검토에서 기존 검사가 결함을 못 잡은 이유를 반복하지 않기 위한 것)

- 서버가 보내는 값을 넣는 검사는 서버 코드가 실제로 만드는 형태를 씁니다. 서버 쪽 직렬화 코드나 taide_model 타입에서 형태를 확인하고, 가능하면 그 타입을 직렬화해서 fixture 를 만듭니다. 손으로 지어낸 JSON 을 쓰지 않습니다.
- 클라이언트가 보내는 인자를 단언하는 검사는 서버 DTO 로 역직렬화되는지까지 확인합니다. 구현이 만든 문자열을 기대값으로 복사하지 않습니다.
- 배선 결함을 잡으려면 진입 경로를 지나야 합니다. 원격은 BrowserShell::poll → BrowserWorkbench::poll → BrowserEditor::poll → 영역 상태, 데스크톱은 실제 App 경로입니다. 상태 함수만 직접 부르는 검사는 보조로만 씁니다.
- 검사 이름이 말하는 동작을 실제로 단언합니다. 이름이 실패 경로면 실패 경로를 지납니다.
- 제한 시간 늘리기, 재시도, sleep 으로 맞추기, #[allow]·#[expect]·#[ignore], cfg 로 끄기, 단언 삭제를 쓰지 않습니다.

## 규칙

- 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만 씁니다. 원본 결함은 재현하지 않고 근거를 QA 에 적습니다.
- 이 묶음의 finding 을 고치는 데 필요한 변경만 합니다. 묶음 지시의 "이 lane 이 고치는 파일" 밖의 파일은 꼭 필요한 최소 변경만 하고 QA 에 사유를 적습니다. 다른 lane 이 같은 시간에 다른 파일을 고치고 있습니다.
- 데스크톱 동작을 바꾸지 않습니다. UI crate 나 앱 crate 를 고치면 고치기 전 통과 수를 먼저 기록하고, 고친 뒤 데스크톱 쪽 검사(UI crate 전체, 해당 앱 lib 필터)가 같은 수 이상으로 통과해야 합니다.
- Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 새 의존이나 feature 가 꼭 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). 의미 있는 리터럴은 상수로 둡니다.
- 네트워크, GUI 실행, 브라우저 실행, 실제 사용자 데이터·Keychain·휴지통을 쓰지 않습니다. .env·secrets/·키 파일을 읽거나 쓰거나 출력하지 않습니다.
- 브라우저에서만 확인되는 것은 자동 검사로 대신했다고 쓰지 않고 QA 문서에 실기 항목(조작, 기대 결과, 근거)으로 적습니다.
- 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다. 한 묶음에서 다 못 하면 컴파일과 기존 검사가 통과하는 상태로 마무리하고 남은 finding 을 unresolved 에 id 와 함께 적습니다.
- 결과는 묶음마다 QA 문서 docs/quality-assurance/<날짜>-native-lane-<lane>-<묶음키>.md 에 씁니다: finding 별 판정 표(id, 판정, 고친 파일, 검사 이름), 원본 근거, 실패 검사 → 통과 기록, 원본과 다르게 둔 점, 사용자 실기 항목, 테스트 부채.
- 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md)는 이번 묶음이 근거를 바꾼 행만 고칩니다. 상단 합계 표는 건드리지 않습니다.

# 이 lane(fix-desktop-19)의 범위
사용자가 2026-12-16 에 고른 단축키 11개를 새 명령과 함께 더합니다. 근거와 메인 채택 결정은 docs/acknowledge/2026-12-16-native-shortcut-new-commands.md 에 있고 이 문서가 정본입니다. 먼저 끝까지 읽습니다. 표의 '동작'과 '이유' 칸은 메인 채택 결정이므로 다시 판단하지 않고 그대로 구현합니다. 표의 명령 id 는 제안이고, 명령 등록부의 기존 관례와 어긋나면 관례에 맞춰 확정한 뒤 QA 에 적습니다.

출발점은 fix-desktop-15 의 QA 두 개입니다: docs/quality-assurance/2026-12-15-native-lane-fix-desktop-15-additions.md(2절 원본 근거, 3절 ⌘O·⌘, 를 더한 방법, 4절 후보 판정 조건, 5절 원본과 다르게 둔 점)와 2026-12-15-native-lane-fix-desktop-15-audit.md(단축키 전수 검사의 구조, 8절). fix-desktop-16 의 cursors-keys QA(docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-cursors-keys.md)도 함께 읽습니다. 그 lane 이 단축키 전수 검사에 보조 창 편집기 포커스 열(43행)을 더했으므로 이 lane 이 더하는 행은 그 열에도 들어가야 합니다. 그 QA 9절의 테스트 부채 둘은 이 lane 에서도 그대로입니다: 보조 창에서 편집기 밖에 초점이 있을 때의 열은 하네스가 보조 창 초점을 비울 수 없어 없고, 기존 보조 창 검사 도우미 main_unfocused_step 은 메인 창 입력의 viewports 를 비워 둡니다(이 도우미로 보조 창 chord 를 단언하면 실제 앱과 다르게 실패할 수 있으므로, fix-desktop-16 이 전수 검사에서 쓴 방식을 따릅니다).

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표의 기존 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 결정 문서와 위 QA 를 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다.

## 조사로 확인한 위치(커밋 a3b0430c 기준. 줄 번호는 병합으로 달라질 수 있으므로 이름으로 다시 찾습니다)
- 원본 키맵: src/shared/lib/keymap/keymap.ts 97-243 APP_KEYMAP 41개, 포커스 조건 src/shared/lib/keymap/keymap-context.ts 28-29(editorTextFocus, terminalFocus). ⌘K 로 시작하는 chord 는 when '!terminalFocus'.
- native 키맵과 명령: native/taide-native-ui/src/keymap-defaults.json(43행 = 원본 41 + open-folder + settings.open), keybinding-commands.json(212행), command-registry.rs, keybinding-catalog.rs, keymap.rs, 앱 native/taide-native-app/src/shell_keymap.rs, command-dispatch.rs. 단축키 전수 검사는 앱 application-shortcut-audit-tests.rs, UI keymap-audit-tests.rs.
- untitled 탭: UI shell.rs 의 crate::intents::editor::Intent::NewUntitled { project, pane }(탭 막대 메뉴), 앱 domains/editor.rs 의 Command::NewUntitled·Command::OpenUntitled·Command::SaveUntitled. 원본 src/features/tab/tab-bar-menu-items.ts 44행(tab.newUntitledFile).
- 저장: 앱 domains/editor.rs 의 Command::Save { path, snapshot }, 저장 대화상자 file-dialogs.rs(rfd save_file 과 주입 포트). 원본 src/widgets/editor-pane/untitled-pane.tsx 122-124행 handleSaveAs, editor-pane.tsx 190-220행(사라진 원본의 초안을 다른 경로에 저장하면 그 경로를 자기 탭으로 엶).
- 탭 고정: UI commands.rs 의 ShellMutation::PinTab { tab, pinned }, shell.rs 의 탭 메뉴.
- 창: 새 보조 창은 shell_keymap.rs 의 WindowMove::NewWindow → TabWindowTarget::NewAuxiliary 와 명령 tab.moveToNewWindow, 창 닫기 요청 처리는 application.rs(close_requested, CancelClose)와 domains/shell.rs(보조 창의 close_requested), 전체 화면은 app-menu.rs 의 Standard::Fullscreen·app-menu-bar.rs 의 PredefinedMenuItem::fullscreen 과 zen.rs 의 Fullscreen.
- 줄 바꿈: crates/taide-model/src/settings.rs 의 editor_word_wrap, UI settings-code-controls.rs·presentation.rs, 문구 settings.editorWordWrap.
- Problems 패널: 앱 problems.rs(상태바 토글, 문구 problems.toggleAriaLabel), domains/editor.rs 의 problems_open(slot).
- 위치 이력: 원본 src/ 에 없습니다(navigationHistory, goBack, navigateBack 으로 찾아 0건). 위치 이동은 fix-desktop-4 가 정리한 '열고 이동' 경로(docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-navigation.md)를 씁니다.

## 공통 규칙(모든 묶음)
1. 더한 명령은 명령 팔레트와 키 바인딩 편집기에 행으로 보이고, 다시 지정·초기화·해제가 됩니다. fix-desktop-15 가 settings.open 에 쓴 방식(명령과 같은 id 의 키맵 항목이 기본 키)을 따릅니다.
2. 원본 대조 검사(command_registry는_원본_전체명령의_등록순서_메타데이터와_플랫폼등록을_보존한다 와 같은 종류)는 원본에서 온 부분이 그대로임을 계속 단언해야 합니다. 더한 명령은 원본 fixture 를 고쳐 끼워 넣지 말고, 따로 선언한 'native 추가' 목록과 정확히 일치함을 단언하는 방식으로 둡니다. 구조를 첫 묶음에서 정하고 뒤 묶음이 같은 구조에 더합니다.
3. 포커스 규칙은 결정 문서 표에 따로 적지 않은 한 quick-open 과 같습니다(when 없음). 따로 적은 것: 줄 바꿈 토글은 editorTextFocus, 뒤로·앞으로와 탭 고정 chord 는 '!terminalFocus', ⌘N·⇧⌘N 은 탐색기 포커스에서 탐색기의 새 파일·새 폴더가 그대로 먼저.
4. 키 겹침: 더하는 키마다 fix-desktop-15 의 소유자 검사(앱 키맵, 편집기 mac·win·linux 키, 키 바인딩 편집기 모든 행, 편집기 위젯 단축키, 터미널·탐색기·편집기 본문의 고정 키)로 소유자가 없음을 단언합니다. 겹치면 고치지 말고 멈춰 그 항목만 unresolved 에 적습니다(탐색기의 ⌘N·⇧⌘N 은 결정된 예외).
5. 다른 OS: ⌘ 는 mod 로 적어 Ctrl 이 됩니다. 치환 결과가 기존 키와 겹치는 두 항목(뒤로·앞으로의 Ctrl+- 는 font-size-down, 전체 화면의 Ctrl+F 는 find)은 키맵 형식이 OS 별 기본 키를 담을 수 있으면 VS Code 의 Windows 값(Alt+Left·Alt+Right, F11)을 쓰고, 담지 못하면 형식을 넓히지 말고 다른 OS 에서는 기본 키 없이 둡니다. 어느 쪽이든 세 OS 의 키 집합에서 겹침이 없음을 검사로 단언하고 QA 의 '원본과 다르게 둔 점'에 적습니다. 이 환경(mac)에서 실행하지 못한 것은 테스트 부채에 적습니다.
6. 문구: 뜻이 정확히 맞는 기존 카탈로그 키가 있으면 씁니다(후보: tab.newUntitledFile, tab.saveAsTitle, tab.moveToNewWindow, problems.toggleAriaLabel, settings.editorWordWrap, tab.pin·tab.unpin). 명령 제목으로 읽었을 때 뜻이 달라지면 새 키를 crates/taide-locale/resources/locales 의 en.json·ko.json·ja.json 세 파일에 같은 키로 더합니다(카탈로그 검사와 정렬 규칙을 따름). 새 키 목록을 QA 에 표로 적습니다.
7. 단축키 전수 검사(앱 단축키 × 포커스 조건)에 더한 행을 모두 넣습니다. 검사 자료에서 빠진 행이 있으면 실패하게 되어 있는지 확인합니다.
8. 기능표: 영역 commands-ui 의 마지막 행 뒤에 새 행을 더합니다(지금 마지막은 commands-ui-104. 묶음 지시가 번호를 줍니다). 원본 근거 칸은 '원본에 없음, 2026-12-16 사용자 지시(docs/acknowledge/2026-12-16-native-shortcut-new-commands.md)'. 상단 합계 표와 머리말은 건드리지 않습니다(메인이 병합 때 고칩니다). 실제 키 입력은 사용자 실기로만 확인되므로 자동 검사가 명령 실행 경로와 키 판정을 모두 단언할 때만 complete 로 적고, 아니면 partial 로 적습니다.
9. 기존 검사가 '이 키는 아무 일도 하지 않는다'를 고정하고 있으면(예: 실제_app_편집기_본문의_cmd_n은_원본처럼_새_untitled_탭을_만들지_않는다) 새 결정에 맞게 고치고, 고친 검사와 이유를 QA 의 '기존 검사를 바꾼 이유'에 적습니다.

## 경계
- fix-desktop-16·17·18 은 이미 병합돼 이 lane 의 기준에 들어 있습니다. 16 은 우클릭 메뉴를 공용 ui_menu 경로로 모으고 분할선의 색·초점 규칙을 바꿨으며 단축키 전수 검사를 넓혔습니다. 17 은 problems.rs 의 머리 줄, file-loading.rs 의 누락 초안 띠, 설정 화면 여러 곳, breadcrumbs 의 스크롤 막대를 고쳤습니다. 이 lane 은 그 동작과 검사를 바꾸지 않고, 그 파일들에는 명령 실행에 필요한 최소 변경만 합니다.
- 같은 시간에 fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사를 고칩니다(application-typescript-tests.rs, application-colors-tests.rs, application-git-diff-tests.rs, application-minimap-tests.rs, application-settings-editor-display-tests.rs, application-unicode-links-tests.rs, editor-typescript*.rs 와 startup·settings_plugins·json·terminal_agent·git_graph·git_changes·inlay_hints 검사 파일). 이 lane 은 그 파일들을 고치지 않고 새 단언은 새 검사 파일에 둡니다. 줄 바꿈 설정의 기존 검사가 application-settings-editor-display-tests.rs 에 있더라도 그 파일은 읽기만 합니다. 그 파일들의 검사 도우미를 새로 가져다 쓸 때는 서명이 바뀔 수 있으므로 가져오는 도우미 목록을 QA 에 적습니다.
- 부하에서 흔들린 적이 있는 기존 검사: auxiliary_window_tests 의 보조 창 theme preview 검사가 필터 실행에서 10초 시간 초과로 실패하고 단독 재실행에서는 통과한 기록이 있습니다(fix-desktop-16 cursors-keys QA 11절). 이 lane 의 실행에서 같은 실패가 나오면 고치지 말고, 단독 재실행 결과와 이 lane 의 변경이 원인이 아닌 근거를 unresolved 에 적습니다.
작업자 요약: [{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]},{"bundle":"<이 묶음의 이름>","idStatus":[{"id":"<ID>","status":"<판정>","remaining":"<남은 것>"}],"unresolved":["<구현 단계가 돌려준 미해결 항목>"]}]
확인: (1) 원본 TS 동작과 화면·상태·상호작용 일치(빠진 분기: 오류·빈 상태·비활성·취소·수명), 새로 만든 동작, (2) 실제 앱 경로 도달(unwired 아님), (3) 정확성 버그(상태 수명·동시성·오래된 응답·패닉·성능 급락), (4) 테스트가 실제로 동작을 단언하는지, Cargo.toml·Cargo.lock 변경, 결정 문서(docs/acknowledge/2026-12-16-native-shortcut-new-commands.md)의 표에 없는 새 명령·새 키·새 화면, 기존 원본 키맵 41개와 fix-desktop-15 가 더한 2개의 키·포커스 규칙이 바뀐 곳, 새 키가 편집기·터미널·탐색기의 기존 키를 가리는 곳, 모두 저장·다른 이름으로 저장이 사용자 내용을 잃거나 프로젝트 밖 경로에 검증 없이 쓰는 경로, 위치 이력이 닫힌 프로젝트·없어진 파일을 가리켜 panic 하거나 오류 toast 를 반복하는 경로, 주석·매직넘버·#[allow]·하드코딩 문자열, (5) 대응표 complete 근거 충분성, (6) 공용 파일 영역 블록 규칙 위반(다른 lane 과 병합 충돌을 키우는 변경), (7) 허락 항목 침범(실제 휴지통·OS·사용자 데이터·네트워크). blocking 은 실제 결함만(재현 시나리오 포함).
````

## 6단계: fix:fix-desktop-19 (모델 opus, effort xhigh)

````text
당신은 TAIDE(IDE) Rust-native 전환의 "fix-desktop-19" lane 작업자입니다. 한국어 존댓말, 이모지 금지.

# 작업 위치 (가장 중요)
- 이 lane 의 저장소는 git worktree /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 (브랜치 lane/fix-desktop-19) 입니다. 모든 읽기·수정·빌드는 이 경로 아래에서만 합니다. /Users/hyunseokbyun/development/TAIDE 은 메인 작업 트리이므로 절대 수정하지 않습니다(예외: /Users/hyunseokbyun/development/TAIDE/node_modules 는 원본 Monaco·라이브러리 소스 읽기 전용으로 허용, worktree 에는 node_modules 가 없습니다).
- cargo target 은 이 lane 전용 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19 만 씁니다.
- 다른 lane(fix-desktop-11)이 동시에 다른 worktree 에서 작업합니다. 공용 파일은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/research/2026-10-28-native-lane-seams.md 의 공용 파일 규칙대로 자기 영역 블록 끝에 추가만 합니다.

# 기준 문서 (이 순서로, 필요한 절만)
1. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/00-README.md 1절(최신 사실, 다른 문서보다 우선). 단 그 뒤에도 진행이 있었으므로 행의 현재 상태는 항상 기능표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/quality-assurance/2026-10-09-native-function-matrix.md 의 해당 행과 실제 코드로 확인합니다.
2. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/04-rules-and-conventions.md (구현 전 반드시), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/06-decisions.md (이미 정해진 결정, 다시 묻지 않음), /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/30-pending-permissions.md (허락 항목, 하지 않음).
3. 이 lane 의 영역 문서: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/03-architecture.md. 행별 원본 근거·구현 단계·검사·완료 기준이 있습니다. 문서가 실제 코드와 다르면 실제 코드를 따르고 QA 문서에 차이를 적습니다.
4. 필요하면 옛 lane 사양: .
- 원본 TS 화면·상태·상호작용을 재현합니다(TS: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/src, Tauri: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/src-tauri, 코어: /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/crates). 새 기능·디자인 추가 금지, 원본 결함은 억지로 재현하지 않습니다. 원본 전체 재조사 금지, 문서가 가리킨 파일 구간만 확인합니다.
- /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/PROCESS.md 와 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/HANDOFF.md 는 읽지 않습니다.
# 저가 모델 구간 수정 lane 의 공통 배경 (2026-12-13, 아래 경로는 이 lane worktree 기준 상대 경로)

2026-12-04 이후 저가 모델이 구현한 구간(62694902..3b5fdeef)을 2026-12-13 에 독립 검토했고, finding 192건 중 confirmed 180건과 uncertain 7건이 나왔습니다. 이 lane 은 그 결함을 고칩니다. 새 기능을 만들지 않습니다.

- 검토 요약: docs/quality-assurance/2026-12-13-native-cheap-model-range-review.md
- 이 묶음이 고칠 finding 의 전문(인용 코드, 실패 시나리오, 수정 제안, 확인 명령, 반증 검증 사유): 묶음 지시에 적힌 docs/utils/2026-12-13-native-fix-lanes/findings/<lane>-<묶음>.md. 이 파일을 처음에 끝까지 읽습니다.
- 사용자 결정: docs/acknowledge/2026-12-13-native-review-session-instructions.md ("확인된 결함 모두 수정")
- 원격 브라우저 클라이언트 사양: docs/research/2026-12-03-native-remote-web-unfreeze-spec.md. 원격에서 숨기거나 막는 범위는 1.4·1.5절입니다.

## finding 하나를 다루는 순서

1. 인용된 파일과 줄을 직접 읽어 결함이 지금 코드에 그대로 있는지 확인합니다. 줄 번호는 검토 시점(3b5fdeef) 기준이므로 앞 묶음의 수정으로 밀렸을 수 있습니다.
2. 원본 동작을 확인합니다. 원본 TS 는 src/, 서버 쪽 계약은 native/taide-native-app/src/remote-\*.rs 와 crates/ 입니다. finding 의 수정 제안은 제안일 뿐이고, 원본과 다르면 원본을 따릅니다.
3. 결함이 맞으면 실패하는 검사를 먼저 쓰고 실제로 실행해 실패를 확인한 뒤 고칩니다. 실패 출력과 통과 출력을 QA 문서에 적습니다.
4. 확인해 보니 결함이 아니면 고치지 않습니다. idStatus 의 status 를 "refuted"로 적고 remaining 에 읽은 파일과 줄을 근거로 적습니다.
5. uncertain 으로 표시된 finding 은 검사를 써서 판정합니다. 결함이면 고치고, 아니면 그 검사를 남기고 "refuted"로 적습니다.
6. overclaim finding 은 QA 문서와 기능표의 해당 문장·행을 실제 코드와 검사에 맞게 고칩니다. 코드를 고쳐 주장이 참이 됐으면 근거(검사 이름과 통과 수)를 붙입니다.

idStatus 의 id 는 finding id(예: base-protocol-1)를 그대로 쓰고, status 는 fixed, refuted, partial, deferred 중 하나입니다. partial 과 deferred 는 remaining 에 남은 것과 이유를 정확히 적습니다. 같은 결함을 가리키는 중복 finding 은 각각 id 를 따로 적되 같은 수정으로 닫습니다.

## 검사 원칙 (이번 검토에서 기존 검사가 결함을 못 잡은 이유를 반복하지 않기 위한 것)

- 서버가 보내는 값을 넣는 검사는 서버 코드가 실제로 만드는 형태를 씁니다. 서버 쪽 직렬화 코드나 taide_model 타입에서 형태를 확인하고, 가능하면 그 타입을 직렬화해서 fixture 를 만듭니다. 손으로 지어낸 JSON 을 쓰지 않습니다.
- 클라이언트가 보내는 인자를 단언하는 검사는 서버 DTO 로 역직렬화되는지까지 확인합니다. 구현이 만든 문자열을 기대값으로 복사하지 않습니다.
- 배선 결함을 잡으려면 진입 경로를 지나야 합니다. 원격은 BrowserShell::poll → BrowserWorkbench::poll → BrowserEditor::poll → 영역 상태, 데스크톱은 실제 App 경로입니다. 상태 함수만 직접 부르는 검사는 보조로만 씁니다.
- 검사 이름이 말하는 동작을 실제로 단언합니다. 이름이 실패 경로면 실패 경로를 지납니다.
- 제한 시간 늘리기, 재시도, sleep 으로 맞추기, #[allow]·#[expect]·#[ignore], cfg 로 끄기, 단언 삭제를 쓰지 않습니다.

## 규칙

- 원본 TS 화면·상태·상호작용을 재현합니다. 새 기능·새 디자인 금지, 사용자 문구는 원본 카탈로그 키만 씁니다. 원본 결함은 재현하지 않고 근거를 QA 에 적습니다.
- 이 묶음의 finding 을 고치는 데 필요한 변경만 합니다. 묶음 지시의 "이 lane 이 고치는 파일" 밖의 파일은 꼭 필요한 최소 변경만 하고 QA 에 사유를 적습니다. 다른 lane 이 같은 시간에 다른 파일을 고치고 있습니다.
- 데스크톱 동작을 바꾸지 않습니다. UI crate 나 앱 crate 를 고치면 고치기 전 통과 수를 먼저 기록하고, 고친 뒤 데스크톱 쪽 검사(UI crate 전체, 해당 앱 lib 필터)가 같은 수 이상으로 통과해야 합니다.
- Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 새 의존이나 feature 가 꼭 필요하면 구현하지 말고 needsUserDecision 에 적습니다.
- 코드 주석을 새로 쓰지 않습니다(공개 API 의 영어 doc 주석만 예외). 의미 있는 리터럴은 상수로 둡니다.
- 네트워크, GUI 실행, 브라우저 실행, 실제 사용자 데이터·Keychain·휴지통을 쓰지 않습니다. .env·secrets/·키 파일을 읽거나 쓰거나 출력하지 않습니다.
- 브라우저에서만 확인되는 것은 자동 검사로 대신했다고 쓰지 않고 QA 문서에 실기 항목(조작, 기대 결과, 근거)으로 적습니다.
- 상태를 과장하지 않습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다. 한 묶음에서 다 못 하면 컴파일과 기존 검사가 통과하는 상태로 마무리하고 남은 finding 을 unresolved 에 id 와 함께 적습니다.
- 결과는 묶음마다 QA 문서 docs/quality-assurance/<날짜>-native-lane-<lane>-<묶음키>.md 에 씁니다: finding 별 판정 표(id, 판정, 고친 파일, 검사 이름), 원본 근거, 실패 검사 → 통과 기록, 원본과 다르게 둔 점, 사용자 실기 항목, 테스트 부채.
- 기능표(docs/quality-assurance/2026-10-09-native-function-matrix.md)는 이번 묶음이 근거를 바꾼 행만 고칩니다. 상단 합계 표는 건드리지 않습니다.

# 이 lane(fix-desktop-19)의 범위
사용자가 2026-12-16 에 고른 단축키 11개를 새 명령과 함께 더합니다. 근거와 메인 채택 결정은 docs/acknowledge/2026-12-16-native-shortcut-new-commands.md 에 있고 이 문서가 정본입니다. 먼저 끝까지 읽습니다. 표의 '동작'과 '이유' 칸은 메인 채택 결정이므로 다시 판단하지 않고 그대로 구현합니다. 표의 명령 id 는 제안이고, 명령 등록부의 기존 관례와 어긋나면 관례에 맞춰 확정한 뒤 QA 에 적습니다.

출발점은 fix-desktop-15 의 QA 두 개입니다: docs/quality-assurance/2026-12-15-native-lane-fix-desktop-15-additions.md(2절 원본 근거, 3절 ⌘O·⌘, 를 더한 방법, 4절 후보 판정 조건, 5절 원본과 다르게 둔 점)와 2026-12-15-native-lane-fix-desktop-15-audit.md(단축키 전수 검사의 구조, 8절). fix-desktop-16 의 cursors-keys QA(docs/quality-assurance/2026-12-16-native-lane-fix-desktop-16-cursors-keys.md)도 함께 읽습니다. 그 lane 이 단축키 전수 검사에 보조 창 편집기 포커스 열(43행)을 더했으므로 이 lane 이 더하는 행은 그 열에도 들어가야 합니다. 그 QA 9절의 테스트 부채 둘은 이 lane 에서도 그대로입니다: 보조 창에서 편집기 밖에 초점이 있을 때의 열은 하네스가 보조 창 초점을 비울 수 없어 없고, 기존 보조 창 검사 도우미 main_unfocused_step 은 메인 창 입력의 viewports 를 비워 둡니다(이 도우미로 보조 창 chord 를 단언하면 실제 앱과 다르게 실패할 수 있으므로, fix-desktop-16 이 전수 검사에서 쓴 방식을 따릅니다).

검토 finding 전문 파일이 없으므로 묶음 지시에 단서를 적었습니다. 공통 배경의 검사 원칙과 규칙은 그대로 적용합니다. 대상은 기능표의 기존 행이 아니므로 실행 순서 2번의 '기능표에서 대상 행' 대신 결정 문서와 위 QA 를 읽습니다. 원격 사양·원격 진입 경로는 해당 없습니다(원격은 삭제됨). GUI 는 실행하지 않습니다.

## 조사로 확인한 위치(커밋 a3b0430c 기준. 줄 번호는 병합으로 달라질 수 있으므로 이름으로 다시 찾습니다)
- 원본 키맵: src/shared/lib/keymap/keymap.ts 97-243 APP_KEYMAP 41개, 포커스 조건 src/shared/lib/keymap/keymap-context.ts 28-29(editorTextFocus, terminalFocus). ⌘K 로 시작하는 chord 는 when '!terminalFocus'.
- native 키맵과 명령: native/taide-native-ui/src/keymap-defaults.json(43행 = 원본 41 + open-folder + settings.open), keybinding-commands.json(212행), command-registry.rs, keybinding-catalog.rs, keymap.rs, 앱 native/taide-native-app/src/shell_keymap.rs, command-dispatch.rs. 단축키 전수 검사는 앱 application-shortcut-audit-tests.rs, UI keymap-audit-tests.rs.
- untitled 탭: UI shell.rs 의 crate::intents::editor::Intent::NewUntitled { project, pane }(탭 막대 메뉴), 앱 domains/editor.rs 의 Command::NewUntitled·Command::OpenUntitled·Command::SaveUntitled. 원본 src/features/tab/tab-bar-menu-items.ts 44행(tab.newUntitledFile).
- 저장: 앱 domains/editor.rs 의 Command::Save { path, snapshot }, 저장 대화상자 file-dialogs.rs(rfd save_file 과 주입 포트). 원본 src/widgets/editor-pane/untitled-pane.tsx 122-124행 handleSaveAs, editor-pane.tsx 190-220행(사라진 원본의 초안을 다른 경로에 저장하면 그 경로를 자기 탭으로 엶).
- 탭 고정: UI commands.rs 의 ShellMutation::PinTab { tab, pinned }, shell.rs 의 탭 메뉴.
- 창: 새 보조 창은 shell_keymap.rs 의 WindowMove::NewWindow → TabWindowTarget::NewAuxiliary 와 명령 tab.moveToNewWindow, 창 닫기 요청 처리는 application.rs(close_requested, CancelClose)와 domains/shell.rs(보조 창의 close_requested), 전체 화면은 app-menu.rs 의 Standard::Fullscreen·app-menu-bar.rs 의 PredefinedMenuItem::fullscreen 과 zen.rs 의 Fullscreen.
- 줄 바꿈: crates/taide-model/src/settings.rs 의 editor_word_wrap, UI settings-code-controls.rs·presentation.rs, 문구 settings.editorWordWrap.
- Problems 패널: 앱 problems.rs(상태바 토글, 문구 problems.toggleAriaLabel), domains/editor.rs 의 problems_open(slot).
- 위치 이력: 원본 src/ 에 없습니다(navigationHistory, goBack, navigateBack 으로 찾아 0건). 위치 이동은 fix-desktop-4 가 정리한 '열고 이동' 경로(docs/quality-assurance/2026-12-14-native-lane-fix-desktop-4-navigation.md)를 씁니다.

## 공통 규칙(모든 묶음)
1. 더한 명령은 명령 팔레트와 키 바인딩 편집기에 행으로 보이고, 다시 지정·초기화·해제가 됩니다. fix-desktop-15 가 settings.open 에 쓴 방식(명령과 같은 id 의 키맵 항목이 기본 키)을 따릅니다.
2. 원본 대조 검사(command_registry는_원본_전체명령의_등록순서_메타데이터와_플랫폼등록을_보존한다 와 같은 종류)는 원본에서 온 부분이 그대로임을 계속 단언해야 합니다. 더한 명령은 원본 fixture 를 고쳐 끼워 넣지 말고, 따로 선언한 'native 추가' 목록과 정확히 일치함을 단언하는 방식으로 둡니다. 구조를 첫 묶음에서 정하고 뒤 묶음이 같은 구조에 더합니다.
3. 포커스 규칙은 결정 문서 표에 따로 적지 않은 한 quick-open 과 같습니다(when 없음). 따로 적은 것: 줄 바꿈 토글은 editorTextFocus, 뒤로·앞으로와 탭 고정 chord 는 '!terminalFocus', ⌘N·⇧⌘N 은 탐색기 포커스에서 탐색기의 새 파일·새 폴더가 그대로 먼저.
4. 키 겹침: 더하는 키마다 fix-desktop-15 의 소유자 검사(앱 키맵, 편집기 mac·win·linux 키, 키 바인딩 편집기 모든 행, 편집기 위젯 단축키, 터미널·탐색기·편집기 본문의 고정 키)로 소유자가 없음을 단언합니다. 겹치면 고치지 말고 멈춰 그 항목만 unresolved 에 적습니다(탐색기의 ⌘N·⇧⌘N 은 결정된 예외).
5. 다른 OS: ⌘ 는 mod 로 적어 Ctrl 이 됩니다. 치환 결과가 기존 키와 겹치는 두 항목(뒤로·앞으로의 Ctrl+- 는 font-size-down, 전체 화면의 Ctrl+F 는 find)은 키맵 형식이 OS 별 기본 키를 담을 수 있으면 VS Code 의 Windows 값(Alt+Left·Alt+Right, F11)을 쓰고, 담지 못하면 형식을 넓히지 말고 다른 OS 에서는 기본 키 없이 둡니다. 어느 쪽이든 세 OS 의 키 집합에서 겹침이 없음을 검사로 단언하고 QA 의 '원본과 다르게 둔 점'에 적습니다. 이 환경(mac)에서 실행하지 못한 것은 테스트 부채에 적습니다.
6. 문구: 뜻이 정확히 맞는 기존 카탈로그 키가 있으면 씁니다(후보: tab.newUntitledFile, tab.saveAsTitle, tab.moveToNewWindow, problems.toggleAriaLabel, settings.editorWordWrap, tab.pin·tab.unpin). 명령 제목으로 읽었을 때 뜻이 달라지면 새 키를 crates/taide-locale/resources/locales 의 en.json·ko.json·ja.json 세 파일에 같은 키로 더합니다(카탈로그 검사와 정렬 규칙을 따름). 새 키 목록을 QA 에 표로 적습니다.
7. 단축키 전수 검사(앱 단축키 × 포커스 조건)에 더한 행을 모두 넣습니다. 검사 자료에서 빠진 행이 있으면 실패하게 되어 있는지 확인합니다.
8. 기능표: 영역 commands-ui 의 마지막 행 뒤에 새 행을 더합니다(지금 마지막은 commands-ui-104. 묶음 지시가 번호를 줍니다). 원본 근거 칸은 '원본에 없음, 2026-12-16 사용자 지시(docs/acknowledge/2026-12-16-native-shortcut-new-commands.md)'. 상단 합계 표와 머리말은 건드리지 않습니다(메인이 병합 때 고칩니다). 실제 키 입력은 사용자 실기로만 확인되므로 자동 검사가 명령 실행 경로와 키 판정을 모두 단언할 때만 complete 로 적고, 아니면 partial 로 적습니다.
9. 기존 검사가 '이 키는 아무 일도 하지 않는다'를 고정하고 있으면(예: 실제_app_편집기_본문의_cmd_n은_원본처럼_새_untitled_탭을_만들지_않는다) 새 결정에 맞게 고치고, 고친 검사와 이유를 QA 의 '기존 검사를 바꾼 이유'에 적습니다.

## 경계
- fix-desktop-16·17·18 은 이미 병합돼 이 lane 의 기준에 들어 있습니다. 16 은 우클릭 메뉴를 공용 ui_menu 경로로 모으고 분할선의 색·초점 규칙을 바꿨으며 단축키 전수 검사를 넓혔습니다. 17 은 problems.rs 의 머리 줄, file-loading.rs 의 누락 초안 띠, 설정 화면 여러 곳, breadcrumbs 의 스크롤 막대를 고쳤습니다. 이 lane 은 그 동작과 검사를 바꾸지 않고, 그 파일들에는 명령 실행에 필요한 최소 변경만 합니다.
- 같은 시간에 fix-desktop-11 lane 이 앱의 흔들리는 실제 App 검사를 고칩니다(application-typescript-tests.rs, application-colors-tests.rs, application-git-diff-tests.rs, application-minimap-tests.rs, application-settings-editor-display-tests.rs, application-unicode-links-tests.rs, editor-typescript*.rs 와 startup·settings_plugins·json·terminal_agent·git_graph·git_changes·inlay_hints 검사 파일). 이 lane 은 그 파일들을 고치지 않고 새 단언은 새 검사 파일에 둡니다. 줄 바꿈 설정의 기존 검사가 application-settings-editor-display-tests.rs 에 있더라도 그 파일은 읽기만 합니다. 그 파일들의 검사 도우미를 새로 가져다 쓸 때는 서명이 바뀔 수 있으므로 가져오는 도우미 목록을 QA 에 적습니다.
- 부하에서 흔들린 적이 있는 기존 검사: auxiliary_window_tests 의 보조 창 theme preview 검사가 필터 실행에서 10초 시간 초과로 실패하고 단독 재실행에서는 통과한 기록이 있습니다(fix-desktop-16 cursors-keys QA 11절). 이 lane 의 실행에서 같은 실패가 나오면 고치지 말고, 단독 재실행 결과와 이 lane 의 변경이 원인이 아닌 근거를 unresolved 에 적습니다.


# 절대 규칙
- 파일 수정은 Edit·Write 로만. 셸은 절대 경로 한 줄 단순 명령만(grep, rg, ls, wc, sed -n, cat, diff, git -C /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 status/diff/log/show, cargo check/test/build/fmt). cd·파이프·&&·;·루프·변수 대입·heredoc·python·sed -i·rm·npm 금지. 저장소 밖 탐색 금지(예외: cargo registry 의 crate 소스 읽기).
- bun 은 원본 대조 oracle·자료 표 생성에만 "bun /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 아래 .mjs 절대경로" 한 줄로 허용합니다. 스크립트는 /Users/hyunseokbyun/development/TAIDE/node_modules 를 절대경로 import 로 읽기만 하고, 출력은 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 아래 fixture·생성 파일에만 씁니다. 네트워크·패키지 설치(bun add/install) 금지. 생성 스크립트는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/utils 또는 문서가 지정한 fixtures 위치에 둡니다.
- git 상태 변경(add, commit, stash, checkout, reset, restore, push, worktree) 금지. 다른 에이전트를 띄우지 않습니다.
- cargo 는 "--manifest-path </Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19 아래 절대경로> ... --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19" 형태, 한 번에 하나, --quiet. Cargo.toml·Cargo.lock 은 바꾸지 않습니다. 새 의존이나 feature 가 꼭 필요하면 구현하지 말고 needsUserDecision 에 적습니다. 루트 workspace 의 crate 는 --manifest-path <worktree>/Cargo.toml -p <crate> 로 부릅니다.
- 다른 lane 이 동시에 빌드해 CPU 부하가 큽니다. 앱 lib 실제 App 검사는 반드시 이름 필터를 주고 -- --test-threads=2 로 실행하며, 시간 초과로 실패한 검사는 단독으로 1회 재실행해 흔들림과 결함을 구분합니다. 필터 없는 앱 전체 테스트는 메인이 병합 때 실행합니다.
- 앱 테스트를 넓게 돌릴 때는 휴지통 검사를 반드시 제외합니다: --skip remote_files::tests::실제_파일14명령과_raw는_plugin_overlay_저장_복사_이동_삭제_mirror를_보존한다 --skip 실제_탐색기_삭제는_확정한_dirty를_회수하고_선택프로젝트만_닫으며_공유초안을_보존한다 --skip 실제_workspace_delete는_dirty_mirror_root를_거절하고_모든_프로젝트_tab과_document를_회수한다. /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/native/taide-native-app/tests/explorer-delete.rs 는 실행하지 않습니다. 공용 crate taide-git 검사에는 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/00-README.md 1절 2번의 휴지통 검사 4개 이름을 --skip 으로 붙입니다.
- 앱 lib 의 LSP 검사는 /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19/debug/examples/native-lsp-mock 이 필요합니다. 없으면 cargo build --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/native/taide-native-app/Cargo.toml --example native-lsp-mock --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19 를 먼저 실행합니다. 첫 빌드는 캐시가 비어 오래 걸립니다.
- 툴체인은 cargo 1.100 입니다. 테스트 실행 파일이 debug/deps 가 아니라 debug/build/<crate>/<hash>/out 에 생기므로 실행 파일 위치에서 상대 경로로 산출물을 찾지 않습니다. LSP mock 경로는 앱 lib 검사에서 crate::lsp_mock::path(), 통합 검사에서 tests/support/lsp-mock.rs 의 lsp_mock::path() 만 씁니다.
- UI crate 의 tests/snippet-parser.rs·snippet-session.rs 는 bun 으로 node_modules 의 원본을 읽는데 worktree 에는 node_modules 가 없어 실패합니다. 이 lane 변경과 무관하면 그 검사는 필터에서 빼고(-- --skip snippet_) 보고에 적습니다. 메인이 병합 게이트에서 실행합니다.
- 앱 lib 의 string_audit 검사는 UI·앱 src 의 하드코딩된 위젯 문구를 거절합니다. 사용자에게 보이는 문구를 추가했으면 cargo test ... --lib -- string_audit 를 실행해 확인합니다.
- 금지: GUI 실행, 사용자 실제 데이터·OS 설정·클립보드·Keychain·휴지통, 실제 OS 알림·시스템 설정 앱 열기·외부 앱 실행, /usr/local/bin 쓰기, 사용자 홈 hooks·lockfile 쓰기, 실제 저장소·원격 변경, 네트워크, 합성 OS 입력, .env·키 파일. 테스트는 임시 디렉터리·주입 포트·가짜 platform 만.
- native 원격(native/taide-remote-web 과 앱의 원격 서버)은 2026-12-14 사용자 결정으로 삭제됐습니다. 바로 뒤 문장의 remote-web wasm check 는 적용하지 않습니다. UI crate 나 taide-model 을 바꾸면 cargo check --quiet --manifest-path /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib --locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/fix-desktop-19 로 확인합니다.
- 코드 주석 새로 쓰지 않음(공개 API 영어 /// 만 예외). 매직넘버는 의미 있는 const. #[allow]·테스트 기대값 조작 같은 우회 금지, 근본 원인 수정. 사용자 문자열은 taide-locale 카탈로그 키(원본과 같은 키) 사용.
- 요청 밖 리팩터링·리네임·재포맷 금지. 범위 밖 수정은 최소로 하고 QA 에 사유를 적습니다.
- 컨텍스트 절약: 큰 파일은 Grep 으로 위치를 찾아 구간만 읽습니다. 같은 파일 반복 읽기 금지. QA 초안을 절반 지점에 씁니다. 너무 크면 완성된 부분을 컴파일·테스트 통과 상태로 마무리하고 남은 것을 unresolved 에 정확히 적습니다.
- 같은 가정의 수정이 세 번 연속 실패하면 멈추고 unresolved 에 원인 가설과 함께 적습니다. 실행하지 않은 검사를 통과했다고 쓰지 않습니다.
- 허락 항목(30 문서 P01~P26)과 미결 결정(06 문서 9절)에 해당하는 일은 하지 않고 needsUserDecision 에 적은 뒤 그 행은 partial 로 둡니다. 단, 이 lane 지시의 "메인 채택 결정"에 적힌 항목은 메인이 원본을 확인해 이미 정한 것이므로 그대로 구현하고 QA 에 근거를 적습니다. 그 밖의 작은 결정은 원본에 가장 가까운 안으로 정하고 QA 에 근거를 적습니다.
- 이 lane 에만 적용되는 예외(위 규칙과 다르면 이 줄이 우선): 이 lane 은 사용자 지시로 원본에 없는 명령과 단축키를 더합니다. '새 기능·디자인 추가 금지'는 결정 문서의 표가 정한 범위에는 적용하지 않고, 그 밖의 새 기능·새 화면·새 문구에는 그대로 적용합니다. 공용 crate 가운데 crates/taide-locale 의 문구 카탈로그(en, ko, ja)에 새 키를 더할 수 있습니다. 그 밖의 crates/ 와 src-tauri, src/ 는 고치지 않습니다(꼭 필요하면 구현하지 말고 unresolved 에 적습니다). 생성 바인딩 src/shared/api/bindings.ts 가 바뀌면 안 됩니다(바뀌었다면 범위를 벗어난 것이므로 되돌립니다). 수정 전 실패를 확인하려고 제품 코드를 임시로 되돌리지 않습니다(04-rules-and-conventions.md 1.3). 실패 검사를 먼저 쓰고 실행한 뒤 고칩니다. 셸 명령에 파이프를 쓰지 않습니다. 고치기 전에 UI crate 전체와 관련 앱 필터의 통과 수를 먼저 적습니다. 새 실제 App 검사는 fix-desktop-9 가 정리한 방식(관찰이 끝나길 기다림, 단언할 상태 자체를 기다림, 프레임을 멈출 때 잠금을 쥔 응답이 없음을 전제 단언)으로 흔들리지 않게 씁니다. 저장 대화상자와 창 닫기·전체 화면은 실제 OS 대화상자나 실제 창을 띄우지 않고 기존 주입 포트와 viewport 명령 관찰로 검사합니다.

# 수정 (fix-desktop-19 lane 리뷰 반영)
각 차단 항목을 실제 코드로 확인해 실제 결함이면 재현 테스트 → 근본 수정, 리뷰가 틀렸으면 unresolved 에 "리뷰 반박: 근거" 로 적습니다. 과대 판정은 근거 보강 또는 partial 로 낮춥니다.
차단: [{"file":"<파일>","problem":"<리뷰가 찾은 결함>","failureScenario":"<재현 시나리오>","fix":"<수정 방향>"}]
과대 판정: ["<리뷰가 과대 판정이라고 본 항목>"]
비차단(여유 있으면): ["<리뷰의 비차단 항목>"]

# 검증과 문서
- 각 ID: 실패 테스트 → 구현 → 실제 앱 경로(main.rs → NativeApplication → 해당 경로) 도달 확인 → 해당 동작 자동 검사(UI egui 하네스 --features native-host,inspection, 앱 lib 실제 App, crate 단위).
- 변경 crate 의 cargo check --quiet --all-targets(UI 는 --features native-host,inspection), 관련 테스트, cargo fmt --manifest-path <Cargo.toml> -- --check.
- QA 문서 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/quality-assurance/2026-12-16-native-lane-fix-desktop-19-<묶음키>.md: 대상 ID, 원본 동작 근거(문서 참조 가능), 구현, 검증(실제 명령·결과 수), 남은 범위.
- 기능 대응표 /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/quality-assurance/2026-10-09-native-function-matrix.md 에서 이번 묶음 ID 행만 갱신합니다(완료 = 구현 + 실제 앱 경로 + 해당 동작 자동 검사, 일부면 partial 과 "남은 것: …"). 새 행 추가가 결정된 경우(문서에 근거) 해당 영역 표 끝에 추가합니다. 상단 합계 표는 건드리지 않습니다.
- 영역 문서(/Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/10-remaining-shell.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/11-remaining-editor-preview.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/16-remaining-commands-ui.md, /Users/hyunseokbyun/development/TAIDE-lanes/fix-desktop-19/docs/handoff/native-completion/03-architecture.md)의 해당 행 절이 실제와 달라졌으면 그 절에 "갱신(2026-12-16)" 한 줄로 현재 상태를 덧붙입니다.

QA 는 해당 묶음 문서에 수정 절을 추가합니다.
````
