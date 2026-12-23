# 새 명령이 필요한 단축키 11개 추가 (2026-12-16)

## 사용자 지시

> (2026-12-15) "keyboard shortcut에 command + o 누르면 open 창이 나와야하는데 그것도없고 shortcut도 다 확인해서 수정 및 고도화해두고"

`fix-desktop-15` 는 이미 있는 명령에 키를 붙이는 것까지만 했고(⌘O, ⌘,), 새 명령이 필요한 후보 11개는 표로 남겼습니다(`docs/quality-assurance/2026-12-15-native-lane-fix-desktop-15-additions.md` 4.2절). 2026-12-16 새 세션에서 선택형으로 물었고 답은 세 묶음 모두였습니다(질문과 답 원문은 `docs/acknowledge/2026-12-14-native-fix-session-instructions.md` 9절).

- 보기 전환 3개: ⌥Z 줄 바꿈 토글, ⇧⌘M 문제 보기, ⌘J 패널 토글
- 파일 3개: ⌘N 새 파일, ⇧⌘S 다른 이름으로 저장, ⌥⌘S 모두 저장
- 창·탭·이동 5개: ⇧⌘N 새 창, ⇧⌘W 창 닫기, ⌃⌘F 전체 화면, 탭 고정, ⌃-·⌃⇧- 뒤로·앞으로

원본 키맵(`src/shared/lib/keymap/keymap.ts` 의 `APP_KEYMAP`)에는 이 키들이 없습니다. "원본과 다름"으로 기록하는 추가입니다.

## 이미 있는 것 (조사, `a3b0430c` 기준)

| 후보 | 원본과 native 에 이미 있는 기능 | 없는 것 |
| --- | --- | --- |
| 줄 바꿈 토글 | 설정 `editorWordWrap`(`crates/taide-model/src/settings.rs` `editor_word_wrap`, 문구 `settings.editorWordWrap`) | 설정을 뒤집는 명령 |
| 문제 보기, 패널 토글 | slot 마다 여닫는 Problems 패널과 상태바의 토글 버튼(문구 `problems.toggleAriaLabel`, 앱 `problems.rs`). 아래쪽 패널은 Problems 하나뿐이고 터미널은 탭 | 토글 명령 |
| 새 파일 | 탭 막대 메뉴의 "New File"(`tab.newUntitledFile`, 원본 `src/features/tab/tab-bar-menu-items.ts` 44행, native `Intent::NewUntitled { project, pane }`) | 명령과 키. 탐색기 포커스의 ⌘N 은 탐색기의 새 파일 |
| 다른 이름으로 저장 | untitled 탭 저장과 원본이 사라진 초안 저장의 저장 대화상자(`tab.saveAsTitle`, 원본 `untitled-pane.tsx` 122-124행, `editor-pane.tsx` 204행, native `file-dialogs.rs` 의 `save_file`) | 보통 파일 탭을 다른 경로로 저장하는 동작 |
| 모두 저장 | 탭 하나의 저장(`Command::Save { path, snapshot }`) | 여러 탭을 한 번에 저장하는 동작 |
| 새 창 | 탭을 새 보조 창으로 옮기는 명령 `tab.moveToNewWindow`(`TabWindowTarget::NewAuxiliary`) | 빈 창. main 창은 하나이고 창은 탭을 옮겨 만드는 보조 창뿐 |
| 창 닫기 | 창의 닫기 버튼이 타는 경로(main 은 종료 확인, 보조 창은 닫기 처리) | 명령과 키 |
| 전체 화면 | 앱 메뉴의 표준 전체 화면 항목(`app-menu-bar.rs` 의 `PredefinedMenuItem::fullscreen`), Zen 모드의 전체 화면 연동(`zen.rs`) | 명령 등록부의 행(키 바인딩 편집기에서 보이고 바꿀 수 있는 행) |
| 탭 고정 | 탭 우클릭 메뉴의 Pin·Unpin(`ShellMutation::PinTab { tab, pinned }`) | 명령과 키 |
| 뒤로·앞으로 | 없음(원본 `src/` 에 위치 이력이 없음) | 위치 이력 전체 |

## 메인이 정한 것

사용자에게 다시 묻지 않고 정한 항목입니다. 바꾸고 싶은 항목이 있으면 그 항목만 알려 주시면 됩니다.

| 명령(id 는 등록부 관례에 맞춰 lane 이 확정) | mac 기본 키 | 동작 | 이유 |
| --- | --- | --- | --- |
| 줄 바꿈 토글 `view.toggleWordWrap` | ⌥Z(코드 편집기에 포커스가 있을 때만) | 설정 `editorWordWrap` 을 뒤집어 저장(설정 화면의 스위치와 같은 경로) | TAIDE 의 줄 바꿈은 전역 설정 하나뿐. ⌥Z 는 터미널과 입력칸에서 글자(Ω)를 치는 키라 편집기 포커스로 한정(VS Code 도 편집기에서만) |
| 문제 보기 `view.toggleProblems` | ⇧⌘M | 포커스된 slot 의 Problems 패널을 여닫음(상태바 토글 버튼과 같은 경로) | VS Code 의 같은 키 |
| 패널 토글 `view.togglePanel` | ⌘J | 위와 같은 동작 | 아래쪽 패널이 Problems 하나뿐이라 두 키가 같은 패널을 여닫음 |
| 새 파일 `file.newUntitled` | ⌘N | 포커스된 pane 에 untitled 탭을 엶(탭 막대 메뉴의 New File 과 같은 경로). 탐색기에 포커스가 있으면 지금처럼 탐색기의 새 파일 | 질문 선택지에 적은 대로 탐색기 동작 유지 |
| 다른 이름으로 저장 `file.saveAs` | ⇧⌘S | 활성 파일 탭의 지금 내용을 저장 대화상자에서 고른 경로에 쓰고, 그 경로를 같은 pane 에 탭으로 엶. 원래 탭은 그대로 둠(저장하지 않은 변경도 그대로). 같은 경로를 고르면 보통 저장. untitled 탭이면 기존 untitled 저장과 같음 | 원본이 사라진 초안을 다른 경로에 저장할 때 "다른 경로는 자기 탭으로 연다"는 원본 동작(`editor-pane.tsx` 190-220행)과 같은 방식. 원래 탭의 변경을 버리지 않아 잃는 것이 없음 |
| 모두 저장 `file.saveAll` | ⌥⌘S | 열려 있는 모든 프로젝트의 모든 pane 과 보조 창에서, 저장하지 않은 변경이 있는 파일 탭을 탭마다 ⌘S 와 같은 경로로 저장. untitled 탭과 ⌘S 가 대화상자·확인을 띄우는 상태의 탭은 건너뜀 | VS Code 의 Save All Files 와 같은 범위. 대화상자를 여러 개 연달아 띄우지 않음 |
| 새 창 `tab.moveToNewWindow`(기존 명령) | ⇧⌘N | 활성 탭을 새 보조 창으로 옮김. 탐색기에 포커스가 있으면 지금처럼 탐색기의 새 폴더 | TAIDE 의 창은 탭을 옮겨 만드는 보조 창뿐이고 빈 main 창을 하나 더 여는 구조가 없음. 빈 창을 원하시면 다중 main 창 구조가 필요해 따로 정함 |
| 창 닫기 `window.close` | ⇧⌘W | 포커스된 창에 닫기 요청을 보냄(창의 닫기 버튼과 같은 경로: main 은 종료 확인, 보조 창은 기존 닫기 처리) | VS Code 의 같은 키 |
| 전체 화면 `window.toggleFullScreen` | ⌃⌘F | 포커스된 창의 전체 화면을 켜고 끔. 앱 메뉴의 표준 항목이 이미 같은 키를 받으면 한 번만 바뀌게 함. Zen 모드의 전체 화면 복원과 어긋나지 않게 함 | macOS 표준 키 |
| 탭 고정 `tab.togglePin` | ⌘K ⇧Enter | 활성 탭의 고정을 켜고 끔(탭 메뉴의 Pin·Unpin 과 같은 경로) | VS Code 의 Pin Editor 키. ⌘K 로 시작하는 기존 chord 들과 같은 규칙(터미널 포커스에서는 받지 않음) |
| 뒤로 `navigation.back`, 앞으로 `navigation.forward` | ⌃-, ⌃⇧-(터미널 포커스에서는 받지 않음) | 창마다 위치 이력(프로젝트, 파일, 커서 위치)을 50개까지 기억하고 앞뒤로 이동. 기록 시점: 활성 코드 탭이 바뀔 때, 위치 이동 요청(정의·참조·심볼·줄 이동·문제·검색 결과)이 커서를 옮길 때, 같은 파일에서 커서가 10줄 넘게 옮겨질 때. 닫힌 파일은 다시 열고, 없어진 파일은 건너뜀. 재시작 뒤에는 남지 않음 | VS Code 의 Go Back·Go Forward 규칙(이력 50개, 10줄 기준)을 줄여 옮김. 원본에 없는 새 기능 |

공통:

- 모든 명령은 명령 팔레트와 키 바인딩 편집기에 행으로 보이고, 다시 지정·초기화·해제가 됩니다.
- 포커스 규칙은 따로 적지 않은 한 quick-open 과 같습니다(편집기, 터미널, 입력칸 어디서나 앱 키가 먼저).
- 갱신(2026-12-23): 사용자가 저장해 둔 단축키가 이 표의 기본 키와 겹치면 사용자가 정한 쪽을 실행합니다. 편집기 동작에 정한 키는 편집기에 초점이 있을 때만 앞섭니다(`docs/quality-assurance/2026-12-23-native-lane-fix-desktop-38-screens.md`).
- 다른 OS 에서는 ⌘ 를 Ctrl 로 바꿉니다. 그 결과가 기존 키와 겹치는 두 항목(뒤로·앞으로의 Ctrl+- 는 글꼴 줄이기, 전체 화면의 Ctrl+F 는 찾기)은 VS Code 의 Windows 값(Alt+Left·Alt+Right, F11)을 쓰고, 키맵 형식이 OS 별 기본 키를 담지 못하면 다른 OS 에서는 기본 키 없이 둡니다. 이 환경에서는 mac 만 실행합니다.
- 새 문구는 뜻이 정확히 맞는 기존 카탈로그 키가 없을 때만 세 언어(en, ko, ja)에 더합니다.
- Cargo 파일은 바꾸지 않습니다. Tauri 화면(`src/`)은 고치지 않습니다.

## 진행

- lane `fix-desktop-19`(지시문 `docs/utils/2026-12-13-native-fix-lanes/fix-desktop-19.json`). 키·명령 등록부와 단축키 전수 검사가 `fix-desktop-16` 의 cursors-keys 묶음과 겹치므로 `fix-desktop-16` 을 병합한 뒤에 실행합니다.
- 실기 항목(키를 실제로 눌러 확인하는 것, 한글 조합 중 동작)은 lane 의 QA 문서와 실기 체크시트에 넣습니다.

## 구현 결과 (2026-12-17, lane `fix-desktop-19`)

병합 커밋 `1f8777ad`(lane 커밋 `54d18847`). 위 표대로 11개 단축키와 명령이 들어갔고, 명령 팔레트와 키 바인딩 편집기에 행으로 보이며 다시 지정·초기화·해제가 됩니다. Cargo 파일과 Tauri 화면(`src/`), 생성 바인딩은 바뀌지 않았습니다. 새 문구 키는 8개입니다(`keymap.toggleWordWrap`, `togglePanel`, `saveAll`, `closeWindow`, `toggleFullScreen`, `togglePinTab`, `navigateBack`, `navigateForward`. 나머지는 기존 키 재사용).

표와 다르게 됐거나 구현하면서 드러난 것:

| 항목 | 실제 동작 | 이유 |
| --- | --- | --- |
| ⇧⌘W 창 닫기(메인 창) | 확인 대화상자 없이 앱이 종료되고, 저장하지 않은 파일은 다음 실행 때 복원되는 초안으로 남습니다 | 표에는 "main 은 종료 확인"이라고 적었지만 실제 닫기 버튼 경로에는 대화상자가 없습니다. 원본 `src-tauri/src/domain/window/commands.rs` 273-289 도 같습니다. 닫기 버튼과 같은 경로를 쓴다는 결정을 따랐습니다 |
| ⌃⌘F 전체 화면 | mac 에서 실제 ⌃⌘F 는 앱 메뉴의 표준 전체 화면 항목이 받습니다. 키 바인딩 편집기에서 이 명령의 키를 바꾸거나 해제해도 메뉴의 ⌃⌘F 는 그대로 동작합니다 | 표준 메뉴 항목은 OS 가 관리합니다(원본 Tauri 메뉴와 같음). 키맵을 따르는 사용자 메뉴 항목으로 바꾸면 원본 메뉴와 달라집니다 |
| ⌥⌘S 모두 저장이 건너뛰는 탭 | untitled 탭, 디스크와 충돌한 탭(선택을 묻는 띠가 떠 있는 상태), 재시작 뒤 초안으로 복원됐지만 한 번도 화면에 표시되지 않은 탭 | 보이지 않는 탭의 선택을 대신하지 않고, 탭 하나의 저장과 같은 경로만 씁니다 |
| ⌥Z 줄 바꿈 토글 | 명령이 받은 ⌥Z 가 편집기에 글자(Ω)로도 들어가던 결함을 함께 고쳤습니다. ⌥Z 로 글자를 넣는 키보드 배열(예: 폴란드어 Pro)에서는 그 글자를 넣을 수 없게 됩니다 | VS Code 도 같은 키를 씁니다. 그 배열을 쓰면 키 바인딩 편집기에서 해제하거나 다시 지정합니다 |
| 뒤로·앞으로 | 다른 OS 에서는 기본 키가 없습니다(지정은 가능) | Ctrl+- 가 글꼴 줄이기와 겹치고 키맵 형식이 OS 별 기본 키를 담지 못합니다 |
| 뒤로·앞으로의 열기 오류 | 권한 오류처럼 열기에 실패하는 항목에서는 오류 toast 를 내고 그 자리에 멈춥니다(없어진 파일과 닫힌 프로젝트는 건너뜀) | 사양이 "없는 대상"만 정했습니다 |

다른 OS(Windows·Linux)에서만 생기는 것(이 앱은 지금 macOS 만 실행합니다. 메인은 모두 "그대로 둠"으로 정했고 검사로 겹침을 정확히 고정했습니다):

- Ctrl+N(새 파일)과 Ctrl+J(패널 토글)가 명령 목록(팔레트, quick-open 등)의 "다음 항목" 키 ⌃N·⌃J 를 가립니다. 목록 이동은 화살표로 됩니다. 원본도 같은 우선순위로 Ctrl+P·Ctrl+K 를 가립니다.
- 키 바인딩 편집기가 Ctrl+Shift+M, Ctrl+J, Ctrl+K 를 편집기 명령 행(원본 mac 라벨)과 충돌로 표시합니다. 실제 키 처리는 겹치지 않습니다.
- Windows 의 AltGr 배열에서 Ctrl+Alt+S(모두 저장)가 글자 입력과 겹칠 수 있습니다(실행해 확인하지 못함).

함께 고친 결함: 같은 id 의 키맵 항목이 있는 명령을 다시 지정하면 `when` 조건을 무시하고 실행되던 것(키 바인딩 재지정 경로).

남은 것: 위치 이력의 기록 경로 가운데 실제 App 검사가 있는 것은 다른 파일의 정의 이동, 탭 활성화, 커서 키, 팔레트 커서 명령, 이력 이동입니다. 참조·peek·outline·breadcrumb·workspace symbol·줄 이동·Problems·검색 결과·문서 링크·F8 은 같은 기록 지점을 지나는 것을 코드 대조로만 확인했습니다(기능표 commands-ui-115 가 partial 인 이유). 실제 키 입력은 사용자 실기입니다(체크시트 W절).
