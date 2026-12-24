# fix-desktop-40 final: 출시 직전 재확인에서 나온 결함

메인이 병합 뒤 직접 눌러 찾은 결함 두 건입니다. 출시 직전 재확인(`docs/utils/2026-12-24-native-release-verify.js`)에서 더 나오는 것은 `fix-desktop-41` 이 받습니다. 둘 다 `editor-find-widget.rs` 의 초점 처리와 이어져 있어 함께 고칩니다.

### r40-find-button-focus. 찾기 창의 단추를 마우스로 누르면 그 뒤로 Escape 와 찾기 단축키가 듣지 않음

- 심각도: 눈에 띔. 평소에 자주 하는 조작입니다(⌘F → 입력 → 다음 일치 화살표를 누름 → Escape).
- 재현: 1400x900 창에서 `lib.ts` 를 열고 ⌘F, `n` 을 입력한 뒤 단추 하나를 누르고 Escape 를 두 번 누릅니다. 시나리오는 `/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/main-1225-pb-*/scenarios/a.json` 입니다. 이전 일치, 다음 일치, 대소문자, 단어, 정규식, 바꾸기 펼치기, 선택 영역에서 찾기, 일치 개수 글자의 여덟 경우 모두 찾기 창이 닫히지 않습니다. 단추의 동작 자체는 됩니다.
- 원본: 옵션 단추(대소문자, 단어, 정규식)를 마우스로 누르면 초점이 찾기 입력으로 돌아갑니다(`node_modules/monaco-editor/esm/vs/base/browser/ui/findinput/findInput.js` 73, 89, 102행). 나머지 단추(`findWidget.js` 의 `SimpleButton`)는 `tabIndex = 0` 이라 스스로 초점을 받습니다. Escape 는 초점이 편집기나 그 안의 창에 있으면 듣습니다(`findController.js` `CloseFindWidgetCommand` 의 `EditorContextKeys.focus`).
- 원인: `native/taide-native-ui/src/editor-find-widget.rs` 의 `input()` 은 초점이 `focus_order` 의 id 안에 있을 때(`owns_focus`)만 키를 받습니다. egui 의 단추는 마우스로 눌러도 초점을 받지 않고, 입력 칸은 바깥을 누르면 초점을 놓으므로 누른 뒤에는 초점을 가진 것이 없습니다.
- 메인 결정: 옵션 단추(바꾸기의 대소문자 유지 포함)를 마우스로 누르면 해당 입력 칸으로 초점을 돌려주고, 이어서 친 글자가 그 칸에 들어갑니다. 이때 입력 칸의 글을 모두 선택하지 않고 커서 자리를 지킵니다. 이전·다음 일치, 바꾸기 펼치기, 선택 영역에서 찾기, 하나 바꾸기, 모두 바꾸기는 누른 단추가 초점을 받습니다. 키보드로 누른 경우의 초점은 지금 동작을 그대로 둡니다. 닫기 단추는 지금처럼 본문으로 초점을 돌립니다.
- 확인: 단추마다 누른 뒤 Escape, ⌥⌘R, Enter 를 일반 편집기와 참조 미리보기에서 봅니다. 대소문자 단추를 누르고 이어서 글자를 쳤을 때 검색어 뒤에 붙는지 봅니다. Git diff 와 검색 편집기도 같은 창을 쓰므로 한 번씩 봅니다.
- 같은 종류로 의심해 확인했지만 정상인 것: 문제 이동 창(F8)의 단추·본문·제목, 참조 미리보기의 목록 행·빈 곳·제목 줄. 누른 뒤 Escape 로 닫힙니다.
- 앱 검사 필터: `찾기`, `peek`

### r40-find-click-through. 찾기 창의 빈 곳을 누르면 뒤에 있는 본문의 커서가 옮겨지고 키가 듣지 않음

- 심각도: 눈에 띔. 일반 편집기와 참조 미리보기(peek) 모두 같습니다.
- 재현: `/Users/hyunseokbyun/development/TAIDE-lanes/parity/lanes/main-1225-pk-padMain/scenarios/a.json`(일반 편집기), `main-1225-pk-padPeek/scenarios/a.json`(peek). 일반 편집기와 peek 에서 두 번씩 눌러 같은 결과입니다. 입력 칸 아래쪽 여백(1000,132)도 같습니다(커서가 2행 23열로 감).
    1. `lib.ts` 를 열고 ⌘F, `a` 를 입력합니다. `1 of 1` 이 보입니다.
    2. 찾기 창 안에서 입력 칸 위쪽의 여백(1400x900 창에서 1000,101)을 누릅니다.
    3. 상태 표시줄이 1행 18열에서 1행 66열로 바뀌고 `? of 1` 이 됩니다(`shots/pm3-regex.png`). 창 뒤 본문의 커서가 옮겨졌습니다.
    4. ⌥⌘R(정규식)과 Escape 두 번이 모두 듣지 않습니다(`shots/pm4-esc1.json`, `shots/pm5-esc2.json`). 여백 대신 본문을 누른 경우(`main-1225-pk-bodyMain`)에는 둘 다 듣습니다.
- 원본: 겹쳐 뜬 창(`OVERLAY_WIDGET`) 위의 누름은 본문 커서를 옮기지 않습니다(`node_modules/monaco-editor/esm/vs/editor/browser/controller/mouseHandler.js` `_onMouseDown`). 누른 뒤 키가 어디로 가는지는 원본에서 확인하지 못했습니다.
- 원인: `native/taide-native-ui/src/editor_surface.rs` 의 `is_pointer_selection`(3722행 부근)이 누름이 시작된 자리(`press.origin`)가 `presentation.options.overlay_widgets` 안인지 보지 않습니다. 이 목록은 끌기 대상(3773행)과 커서 모양(3923행)에만 쓰입니다. `editor-find-widget.rs` 의 `overlay` 는 바탕을 `Sense::hover()` 로만 잡습니다. 누른 뒤 키가 듣지 않는 것은 `r40-find-button-focus` 와 같은 원인입니다.
- 메인 결정: 찾기 창(과 `overlay_widgets` 에 든 다른 창) 위에서 시작한 누름은 본문의 커서, 선택, 끌기 선택, 접기 단추를 건드리지 않습니다. 찾기 창의 빈 곳을 눌러도 누르기 전의 초점(찾기 입력이나 본문)이 그대로 남아 Escape 와 찾기 단축키가 계속 듣습니다. 본문에서 시작해 찾기 창 위로 끌고 가는 선택은 지금처럼 됩니다.
- 확인: 여백과 일치 개수 글자를 각각 눌러 커서·선택·초점이 그대로인지, 이어서 ⌥⌘R 과 Escape 가 듣는지 일반 편집기와 peek 에서 봅니다. 오른쪽 단추와 두 번 누르기도 봅니다.
- 앱 검사 필터: `찾기`, `peek`
