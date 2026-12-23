# fix-desktop-39 robust: 앞 lane 들이 넘긴 결함

앞 lane 의 QA 와 리뷰에서 나온 것입니다. 점검자의 재현 시나리오가 없는 항목은 먼저 재현부터 합니다.

### r39-nsfont-null. 시스템 글꼴을 읽다가 앱이 panic 함

- 심각도: 출시를 막음(시작할 때 앱이 죽을 수 있음). 드묾.
- 어디서 나왔나: lane 30, 32, 38 의 앱 검사가 부하 중에 한 번씩 `+[NSFont monospacedSystemFontOfSize:weight:]` 의 NULL 반환으로 panic 했습니다(`native/taide-native-app/src/ui-fonts.rs` 의 `system_face`). objc2 가 만든 함수는 NULL 이 아닌 것을 전제로 해 NULL 이면 panic 합니다. 제품도 시작할 때 이 함수를 부릅니다.
- 할 일: (가) NULL 이 와도 panic 하지 않고, 부르는 쪽(`prepare`, `terminal_fonts`)이 이미 가진 대체 글꼴 경로로 넘어가게 합니다. NULL 을 돌려줄 수 있는 다른 AppKit·CoreText 호출(emoji-system.rs 의 CTFont 포함)도 찾아 같은지 봅니다. (나) 왜 NULL 이 오는지 찾습니다. 여러 thread 가 동시에 부를 때만인지, 부하만으로도 오는지 검사 실행 파일을 낮은 우선순위로 여러 개 돌려 재현합니다. 여러 thread 가 원인이면 제품이 이 함수를 어느 thread 에서 부르는지 확인하고, 동시에 부를 수 있으면 한 번에 하나만 부르게 합니다. 재현하지 못하면 (가)만 하고 그렇게 적습니다.
- 대체 글꼴로 시작했을 때 다음 실행에서는 정상 글꼴로 돌아와야 합니다(잘못된 결과를 저장하지 않음).

### r39-terminal-paste. 터미널에 64KB 를 넘는 글을 붙여넣을 수 없음

- 심각도: 눈에 띔(긴 로그나 문서를 에이전트 CLI 에 붙여넣을 때).
- 어디서 나왔나: lane 34 의 두 QA 문서. 메뉴 붙여넣기는 `domains/terminal_agent.rs` 의 `TERMINAL_CLIPBOARD_BYTES` 에서 번역되지 않은 내부 오류로, ⌘V 는 `terminal_surface.rs` 의 `INPUT_BYTES`(4092행 부근)에서 막힙니다. 원본 xterm 에는 상한이 없습니다.
- 메인 결정: 큰 글도 붙여넣어집니다. 입력 대기열이 한 조각(64KB)씩 받는 구조는 두고, 큰 글을 조각으로 나눠 순서대로 보냅니다. bracketed paste 의 시작과 끝 표시는 전체에 한 번만 붙습니다. 보내는 동안 이어서 친 글자가 붙여넣은 글 사이에 끼면 안 됩니다. 프로그램이 입력을 천천히 읽어도 앱이 멈추지 않아야 합니다. 상한은 다른 자리의 클립보드 상한과 같은 자릿수(예: 16MiB)로 두고, 넘으면 번역된 문구로 알립니다(카탈로그에 맞는 키가 없으면 unresolved 에 적음).
- 확인: 실제 PTY 에서 `cat > 파일` 로 1MB(한글 포함)를 받아 바이트가 같은지 봅니다. 시스템 클립보드는 쓰지 않고 검사용 클립보드를 주입합니다.

### r39-peek-find. 참조 peek 안의 찾기 창이 Escape 로 닫히지 않음

- 심각도: 눈에 띔.
- 어디서 나왔나: lane 37 의 keys QA unresolved. 미리보기 본문에 초점이 있으면 Escape 를 두 번 눌러도 찾기 창도 peek 도 닫히지 않고 ⌥⌘R 도 듣지 않습니다. `native/taide-native-app/src/editor-locations.rs` 2075행 부근의 키 처리가 `editor_find_widget::editor_shortcut` 을 부르지 않습니다.
- 할 일: 본문 편집기(`domains/editor.rs`)와 같은 규칙으로 처리합니다. 제안 목록이 떠 있을 때 미루는 조건도 같게 합니다. 기능표 editor-28 을 complete 로 되돌릴 근거를 적습니다.

### r39-missing-root-draft. 켜 둔 채 프로젝트 폴더가 사라지면 저장하지 않은 내용을 잃음

- 심각도: 데이터를 잃음. 드묾(외장 디스크를 뺀 경우 등).
- 어디서 나왔나: lane 35 의 project QA unresolved(seen-1, seen-2). (가) 저장하지 않은 문서가 있는 프로젝트의 폴더가 사라지면 종료 때 초안 저장이 NotFound 로 실패하고 마지막 자동 보관 뒤의 입력을 잃습니다. 앱 `persistence.rs` 의 `write_mirror` 와 `crates/taide-runtime/src/file_actions.rs` 의 `file_mirror_dirty` 가 폴더가 있어야 하는 `ensure_within_root` 를 씁니다. (나) 그 탭으로 돌아오면 저장하지 않은 본문 대신 '열린 프로젝트 루트 밖의 경로입니다'가 보입니다.
- 메인 결정: 초안은 앱 데이터 폴더에 쓰는 것이므로 프로젝트 폴더가 없어도 저장합니다. lane 35 가 만든 `missing_draft::draft_owner` 처럼 사라진 폴더의 경로를 앱 데이터의 초안에 한해 받아들입니다. 파일 읽기·쓰기의 경로 규칙은 약하게 만들지 않습니다. 고친 문서의 탭은 본문을 계속 보이고 편집할 수 있어야 합니다. 파일 하나만 바깥에서 지웠을 때의 동작(`application-file-loading-tests.rs` 가 고정)은 그대로 둡니다.
- fix-desktop-36 이 종료와 초안 저장을 고쳤으므로 그 QA(lifecycle, documents)를 먼저 읽고, 이미 고쳐졌으면 다시 눌러 확인한 뒤 fixed 로 적습니다.
