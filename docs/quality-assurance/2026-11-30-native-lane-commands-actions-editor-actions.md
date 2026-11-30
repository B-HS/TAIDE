# commands-actions lane 묶음 1/2: editor-actions

> 작성일: 2026-11-30 · 작업 위치: worktree `/Users/hyunseokbyun/development/TAIDE-lanes/commands-actions`(브랜치 `lane/commands-actions`), target `/Users/hyunseokbyun/development/TAIDE-lanes/targets/commands-actions`
> 기준 문서: `docs/handoff/native-completion/16-remaining-commands-ui.md` 3.7, `11-remaining-editor-preview.md` 3.5, `15-remaining-settings.md` settings-67, 1차 결과 `docs/quality-assurance/2026-11-09-native-lane-editor-unicode-links-actions.md`
> 시작 상태: 미커밋 변경 없음(`git status` clean, HEAD `2d705941`). 경로 약어: UI = `native/taide-native-ui`, ED = `native/taide-native-editor`, APP = `native/taide-native-app`, MON = 메인 저장소 `node_modules/monaco-editor/esm/vs`.

## 1. 대상 ID와 판정

| ID | 판정 | 요지 |
| --- | --- | --- |
| commands-ui-43 `monaco.*` 실행 | partial | Unavailable 13개 → 5개. 남은 실행 대상은 색 선택기 1개(`showOrFocusStandaloneColorPicker`, editor-color lane·editor-91)뿐이고, 나머지 4개는 결정 2 A(원본 무동작) 비활성 |
| editor-34 Monaco 액션 팔레트·키 | partial | commands-ui-43과 같은 범위. 남은 것 색 선택기 1개 |
| editor-92 구문 강조 복사 | complete | HTML+평문을 주입 HTML 클립보드 포트에 기록, 평문 문서·다중 커서는 평문만(원본 `getRichTextToCopy` 규칙), 줄 HTML은 원본 `tokenizeLineToHTML` oracle과 같음. 처음 판정 때는 토큰 공급이 빠져 단색이었음(리뷰 지적) → 7절에서 수정·검사 강화 뒤 다시 complete |
| editor-93 Paste As | complete | 원본 TS 실행 경로(웹 환경)대로 `pasteAs`·`pasteAsText` 모두 주입 클립보드 평문의 일반 붙여넣기. 근거와 확인 요청은 4절 1 |
| settings-67 편집한 키 반영 | partial | 재측정 UI `mac routed=213 unrouted=5`, `other routed=210 unrouted=5`, App `accepted=208 rejected=10`. 거절은 (가)·(나)·(다)와 (라) 색 선택기 1개 |

## 2. 원본 동작 근거

- 활성 조건: `src/shared/lib/monaco/monaco-action-commands.ts` 12-45(`MONACO_ACTION2_IDS`는 항상 활성, 나머지는 `activeEditorActionIds`). 제목·기본 키 표시는 `src/shared/lib/monaco/monaco-actions.ts` 134·226·294-304·428-429·468·621.
- gotoLine: MON `editor/standalone/browser/quickAccess/standaloneGotoLineQuickAccess.js` 40-54(precondition 없음, mac ⌃G, 그 밖 Ctrl+G). quickOutline: `standaloneGotoSymbolQuickAccess.js` 44-56(precondition `hasDocumentSymbolProvider`, ⇧⌘O/Ctrl+Shift+O). 결정 4 A(메인 채택 결정 2)로 기존 팔레트 `:`·`@` 모드.
- inPlaceReplace: MON `editor/contrib/inPlaceReplace/browser/inPlaceReplace.js` 45-148(precondition `writable`, up은 `run(id, false)`·down은 `run(id, true)`, ⇧⌘,/⇧⌘., 주 선택만, 여러 줄 무동작, `diff > 1`이면 선택 확장, 앞뒤 undo stop, 350ms 장식), `inPlaceReplaceCommand.js` 13-23(커서 규칙), `common/services/editorWebWorker.js` 257-279(빈 선택은 커서 뒤 1글자, 단어가 없으면 null), `common/languages/supports/inplaceReplaceSupport.js` 전체, `inPlaceReplace.css`(`.monaco-editor.vs .valueSetReplacement` 2px outline, `editorBracketMatch.border` light `#B9B9B9`, `common/core/editorColorRegistry.js` 58).
- toggleTabFocusMode: MON `editor/contrib/toggleTabFocusMode/browser/toggleTabFocusMode.js` 10-38(Action2, 창 전역 `TabFocus`, mac ⌃⇧M·그 밖 Ctrl+M).
- 구문 강조 복사: MON `editor/contrib/clipboard/browser/clipboard.js` 139-186, `browser/controller/editContext/clipboardUtils.js` 17-58·102-108(`text/plain` + `text/html`), `common/viewModel/viewModelImpl.js` 819-902(plaintext·다중 선택은 null, 빈 선택은 줄 전체, 글꼴 목록 정리, `<div style=…white-space: pre;">`), `common/languages/textToHtmlTokenizer.js` 21-112, `common/encodedTokenAttributes.js` `getInlineStyleFromMetadata`, `base/common/color.js` 382-384(`formatHex`는 알파 제외), `common/config/fontInfo.js` 152-168(기본 글꼴), TS `src/shared/lib/font-stack.ts`(글꼴 스택).
- Paste As: MON `editor/contrib/dropOrPasteInto/browser/copyPasteContribution.js`(pasteAs·pasteAsText → `CopyPasteController.pasteAs` → `editor.action.clipboardPasteAction`), `clipboard.js` 250-305(웹에서는 `triggerPaste`가 undefined → `clipboardService.readText()` 뒤 `Handler.Paste` 직접 실행), `platform/clipboard/browser/clipboardService.js` 53-56(`triggerPaste` undefined), `browser/widget/codeEditor/codeEditorWidget.js` 870·1424(`onWillPaste`는 DOM paste 이벤트에서만 발생하므로 `CopyPasteController.handlePaste`의 picker가 돌지 않음).
- showExcludeOptions: MON `editor/contrib/unicodeHighlighter/browser/unicodeHighlighter.js` 564-576(인자 없는 실행은 구조 분해 TypeError → 무동작, 결정 2 A).

## 3. 구현

### 3.1 UI registry·팔레트·키맵

- `UI/command-registry.rs`: `PaletteEntry::{Line, Symbol}`, `DocumentEdit::{InPlaceReplace(Direction), PasteAsText, CopyWithSyntaxHighlighting}`, `Run::ToggleTabFocusMode`, `EDITOR_COMMANDS_AVAILABLE`. `execution`에서 gotoLine → `OpenPalette(Line)`, quickOutline → `OpenPalette(Symbol)`, inPlaceReplace 2 → `InPlaceReplace`, pasteAs·pasteAsText → `PasteAsText`, 구문 강조 복사 → `CopyWithSyntaxHighlighting`, toggleTabFocusMode → `ToggleTabFocusMode`. `editor_action_ids`: 구문 강조 복사는 읽기 전용에서도 활성(precondition 없음), inPlaceReplace·paste는 기존 `EditDocument` 읽기 전용 제외 규칙, tab focus는 Action2라 목록에서 뺌(`Enablement::Always`).
- `UI/command-palette-query.rs` `entry_query`: `Line` → `:`, `Symbol` → `@`. 팔레트에서 실행하면 기존 `Run::OpenPalette` 분기가 질의를 바꿉니다.
- 새 `UI/editor-commands-keymap-defaults.json`(키맵 `include_str!` 목록 끝, `EDITOR_COMMANDS_AVAILABLE`): gotoLine mac `ctrl+G`·win/linux `mod+G`, quickOutline `mod+shift+O`, inPlaceReplace.up `mod+shift+,`·down `mod+shift+.`, toggleTabFocusMode mac `ctrl+shift+M`·win/linux `mod+M`. 구문 강조 복사·paste 2개는 원본 기본 키 없음(`primary: 0`).
- `UI/editor_surface.rs`: 창(viewport)별 egui 메모리 `toggle_tab_focus_mode`·`is_tab_focus_mode`. 켜지면 focus lock filter의 `tab`을 끄고 `key_action`이 Tab·⇧Tab을 소비하지 않아 egui 포커스 이동이 일어납니다.

### 3.2 ED `inplace-replace.rs`(새 파일)

- `navigate_value_set`: `BasicInplaceReplace.doNavigateValueSet` 이식. JS `Number(text)`·`parseFloat(text)`(공백 trim, `Infinity`, 0x/0o/0b, 소수·지수 문법), `Math.pow(10, len - (lastIndexOf('.') + 1))`, `Math.floor`, `String(n)`(기존 `json_symbols::number_string`)을 그대로 따릅니다. 값 집합 4개 순환.
- `replacement`·`run`: worker·컨트롤러 규칙(한 줄 선택, 빈 선택은 커서 뒤 1글자, 단어는 `cursor_commands::word_range` + 언어 word pattern, 단어가 없으면 무동작, `diff > 1`이면 새 값 선택, 아니면 커서 열 `min(head, 새 끝)`), `Plan`·`apply_step(SEPARATE_STEP)`로 undo 1단계, 보조 커서는 원본 `Cursor.executeCommand`처럼 편집 전에 지움(7절, 처음 구현은 추적해 남겼음), 읽기 전용은 `EditorError::ReadOnly`. 바뀐 범위를 돌려줍니다(`HIGHLIGHT_MILLISECONDS` 350).
- oracle: `docs/utils/2026-11-30-monaco-inplace-replace-oracle.mjs`(bun, 원본 `BasicInplaceReplace.INSTANCE.doNavigateValueSet`) → `ED/tests/fixtures/inplace-replace-oracle.rs` 96 사례(48 문자열 × 2 방향).

### 3.3 APP 실행 경로

- inPlaceReplace: `APP/command-dispatch.rs` `apply_document_edits_with_cursor`가 `inplace_replace::run`(언어 word rules)을 부르고 바뀐 범위를 새 인자 `replaced_values`로 돌려줍니다. `show_document`가 `domains::editor::State.value_replacements`(view별 범위·revision·350ms 기한)에 넣고, 밝은 테마일 때만 `editor_highlights::Colors.value_replacement`(`editorBracketMatch.border`, 기본 `#B9B9B9`) 2px 바깥 테두리를 geometry 위에 그립니다. 편집으로 revision이 바뀌거나 기한이 지나면 지웁니다.
- toggleTabFocusMode: `shell_keymap::intent` → `intents::editor::Intent::ToggleTabFocusMode` → `apply_editor_intent`가 `toggle_tab_focus_mode(context)`.
- pasteAs·pasteAsText: `show_document`가 대기 편집을 꺼내 `editor_context_menu::Request::for_action(.., Action::Paste)`(기존 `run_selected_text`를 이 함수로 공통화)를 `Command::EditorContextMenu`로 보내면, 기존 우클릭 Paste 경로(`run_editor_context_menu` → `Clipboard::begin` → worker `read_clipboard` → `apply_editor_menu_clipboard` → `editing::paste` + formatOnPaste 입력)를 그대로 탑니다.
- 구문 강조 복사: 새 `APP/editor-rich-copy.rs`가 `getRichTextToCopy`·`tokenizeLineToHTML`을 이식합니다(frame tokens의 span → UTF-16 끝 위치·`TokenStyle`, 탭 폭·전각 2칸, Windows에서만 `&#160;` 교대, `&lt;`·`&gt;`·`&amp;`·`&#00;`·U+FFFD 치환, `font-family`는 TS 글꼴 스택 + 원본 정리 규칙, 색은 편집기 전경·배경). `show_document`가 HTML을 만들면 새 `Command::EditorRichCopy`를 `intercept_editor_command`가 받아 `ClipboardOperation::CopyHtml`로 worker에 넘기고, worker는 새 포트 `HostIntegrations.html_clipboard`(`ClipboardHtmlWriter = Fn(html, text)`, 기본은 arboard `set_html(html, Some(text))`)에 씁니다. HTML이 없으면(plaintext·다중 커서) 기존 Copy 경로로 평문만 씁니다. 응답은 Copy와 같이 `remember_clipboard`.
- 검사용 `HostBridge::connect_with_html_clipboard_ports`(기존 `connect_with_clipboard_ports`가 기본 HTML 포트로 위임).

### 3.4 실제 앱 경로 도달

`main.rs` → `NativeApplication` → 키맵·팔레트 → `command_dispatch::intent_with_editor` → `ShellIntent::Editor(Intent::EditDocument{..})`(inPlaceReplace·paste·복사) 또는 `ShellIntent::Commands(Intent::OpenPalette(..))`(gotoLine·quickOutline)·`ShellIntent::Editor(Intent::ToggleTabFocusMode)` → `apply_editor_intent`/`show_document`/`HostBridge` worker. App 검사 5개가 팔레트와 원본 기본 키 양쪽으로 이 경로를 돕니다.

## 4. 원본과 다르게 둔 점·작은 결정(근거)

1. Paste As(editor-93): 메인 메모는 "평문 공급자만 있으면 항목 하나"였으나, 원본 TS는 웹 환경이라 `clipboardService.triggerPaste`가 undefined이고 `readText()` 뒤 `Handler.Paste`를 직접 부릅니다(2절). DOM paste 이벤트가 없으므로 `CopyPasteController.handlePaste`의 picker·스니펫 편집이 돌지 않고, 결과는 다중 커서 분배·formatOnPaste를 포함한 일반 붙여넣기입니다. 11 문서 3.5 (d) 8의 "바로 적용" 및 16 문서의 "결과는 일반 붙여넣기와 같음"과 같은 결론으로 picker 없이 구현했습니다. 11 문서의 "pasteAsText는 붙여넣기 포맷을 건너뜀"은 원본 웹 경로(`_paste` → `onDidPaste` → formatOnPaste)와 달라 따르지 않았습니다. picker를 원하면 메인 확인이 필요합니다(반환 `needsUserDecision`). 갱신(2026-11-30): 메인 채택 결정 (3)으로 picker 없이 유지하기로 닫혔습니다(7.5 4의 갱신 참조).
2. quickOutline 활성: 원본 precondition `hasDocumentSymbolProvider`는 언어별 공급자 유무입니다. native에는 문서별 공급자 유무 판정이 없어 편집기가 있으면 활성이고, 공급자가 없으면 `@` 모드가 빈 목록·"결과 없음"을 보입니다.
3. 키 조건: 원본 gotoLine·quickOutline은 `EditorContextKeys.focus`(위젯 포함), tab focus는 조건 없는 Action2 키입니다. 편집기 기본 키 JSON 형식은 `editorTextFocus`로 고정이라 본문 포커스에서만 키가 동작합니다(standalone 키 서비스도 편집기 컨테이너에서만 키를 받음).
4. inPlaceReplace 강조: 원본 CSS는 `vs`(밝은 기본) 테마에서만 outline을 그립니다. native `ThemeType::Light`에서만 그립니다. 기한 안 편집은 원본 장식 추적 대신 지웁니다. peek 미리보기 편집기(`apply_document_edits` 래퍼)는 값은 바꾸고 강조는 그리지 않습니다.
5. inPlaceReplace 숫자: `Math.pow`는 `f64::powf`로 옮겼습니다. 지수 0..=22는 정확값이라 같고, oracle의 24자리 사례도 같았습니다. 그보다 긴 숫자 문자열의 1ulp 차이 가능성은 남습니다. 빈 선택의 "커서 뒤 1글자"는 UTF-16 1단위가 아니라 문자 1개(보조 평면 문자의 반쪽 서로게이트를 만들지 않음).
6. 구문 강조 복사: 토큰은 같은 프레임에 편집기가 받은 토큰(`SyntaxLease::cached_tokens`, 지금까지 토큰화된 줄, 7절)을 쓰고, 토큰이 없는 줄은 기본 전경색 한 토큰입니다(원본 `getLineTokens`도 강제 토큰화하지 않음). `font-size`·`line-height`는 f32 표시라 zoom으로 생긴 긴 소수(JS f64 표기)와 자릿수가 다를 수 있습니다. 색 map은 Shiki 연결의 colorMap 대신 편집기 전경·배경색입니다.
7. 원본 일반 ⌘C도 `copyWithSyntaxHighlighting`(기본 true, 65536자 미만)으로 HTML을 함께 씁니다. 이 묶음은 `clipboardCopyWithSyntaxHighlightingAction`만 연결했고 native 일반 복사는 평문만입니다(5절 남은 범위).
8. 공용 파일 변경(최소): `APP/host.rs`에 HTML 포트 필드·생성자 1개·기본 writer(라우팅 변경 없음), `APP/editor-highlights.rs` `Colors.value_replacement` 필드(+ 검사 literal 1줄), `APP/domains/editor.rs` `State.value_replacements`·`Command::EditorRichCopy`·intercept 분기·`show_document` 블록, `APP/editor-context-menu.rs` `Request::for_action`·`ClipboardOperation::CopyHtml`. 새 App 검사 파일은 이 lane 영역 `APP/domains/commands.rs` 끝에 선언했습니다.

## 5. 검증(실제 실행)

| 명령(요지, 모두 `--locked --offline --target-dir …/targets/commands-actions`) | 결과 |
| --- | --- |
| `bun docs/utils/2026-11-30-monaco-inplace-replace-oracle.mjs` | exit 0, `{"texts":48,"cases":96}` |
| `bun docs/utils/2026-11-30-monaco-rich-copy-oracle.mjs` | exit 0, `{"cases":8}`(처음 실행은 Monaco 모듈 타이머로 종료되지 않아 중단 → `process.exit(0)` 추가 뒤 재실행) |
| `cargo test … ED --test inplace-replace` | 5 통과(oracle 96 사례 포함) |
| `cargo test … ED`(전체) | 전부 통과(무시 1은 기존) |
| `cargo test … UI --features native-host,inspection -- --skip snippet_ --test-threads=2` | lib 263 + 통합 검사 전부 통과, `snippet-parser`만 worktree에 `node_modules`가 없어 실패(이 lane 무관, 메인 게이트 몫). 실패로 멈춘 뒤 `--test workbench --test theme-portable` 49 통과 |
| `cargo test … UI --features native-host,inspection --test editor_surface -- tab_focus` | 1 통과(처음 1회 `context.data` 안 `viewport_id` 재잠금 교착 → key를 밖에서 계산하도록 고침) |
| `cargo test … UI --lib -- command_registry keymap command_palette_query`(feature 있음·없음 각각) | 31 · 31 통과 |
| `cargo test … UI --lib -- --nocapture 모든_catalog_행의_override` | `settings-67 platform=mac routed=213 unrouted=5`, `platform=other routed=210 unrouted=5`, 미라우팅: hover verbosity 2·goToLocation·showOrFocusStandaloneColorPicker·unicodeHighlight.showExcludeOptions |
| `cargo test … APP --lib -- --test-threads=2 editor_actions_tests editor_rich_copy` | 8개 중 7 통과·1 실패(in place replace: 팔레트 실행 뒤 1프레임만 그려 편집 전 값을 읽음, 검사 쪽 원인) → 검사를 `wait`로 고쳐 단독 재실행 1 통과 |
| `cargo test … APP --lib -- --test-threads=2 command_dispatch shell_keymap keymap editor_highlights context_menu_tests string_audit unicode_links settings_consumers editor_actions editor_rich_copy domains::commands::tests --skip <휴지통 3개>` | 124 통과 |
| `cargo test … APP --lib -- --nocapture override로_라우팅되는_catalog_명령의` | `settings-67 accepted=208 rejected=10`: `terminal.copyImeDebug`, `app.showPerfSnapshot`, `tab.moveToMainWindow`, hover verbosity 2, `goToLocation`, `showOrFocusStandaloneColorPicker`, `unicodeHighlight.showExcludeOptions`, `terminal-jump-to-previous/next-command` |
| `cargo check … APP --all-targets` | 통과(기존 경고만) |
| `cargo check … UI --all-targets --features native-host,inspection` | 통과(기존 `tests/workbench.rs` 경고만). feature 없는 `--all-targets`는 기존 `tests/workbench.rs`의 `inject_panic`(inspection 전용) 때문에 실패 — 이 묶음 이전부터의 상태 |
| `cargo check … taide-remote-web --target wasm32-unknown-unknown --lib` | 통과(기존 dead_code 경고만) |
| `cargo fmt … -- --check` app·ui·editor | `cargo fmt` 실행 뒤 통과, 바뀐 파일은 이 묶음 파일뿐(`git status`) |

App 검사 5개(`APP/application-editor-actions-tests.rs`): `실제_app_go_to_line과_symbol은_팔레트와_원본_기본_키로_콜론과_골뱅이_모드를_연다`, `실제_app_in_place_replace는_팔레트와_원본_기본_키로_값을_바꾸고_짧은_강조를_남긴다`, `실제_app_tab_focus_모드는_팔레트와_원본_기본_키로_창_값을_뒤집는다`, `실제_app_paste_as_text와_paste_as는_주입_클립보드의_평문을_선택_위치에_붙인다`, `실제_app_구문_강조_복사는_주입_클립보드에_html과_평문을_함께_쓰고_평문_문서는_평문만_쓴다`. UI 검사: registry `편집기_액션_묶음은_원본_조건대로_실행_경로와_활성을_가진다`, 목록 고정 `실행_경로가_없는_monaco_액션은_남은_목록과_같다`(5개), 키맵 `편집기_액션_기본_키는_원본_monaco_kb_opts대로_플랫폼별_id를_낸다`, editor surface `tab_focus_모드에서는_tab과_shift_tab이_들여쓰지_않고_포커스를_다음_위젯으로_옮긴다`. APP 단위: `editor-rich-copy-tests.rs` 3개(oracle 8 사례, 글꼴 목록, 문서 HTML·평문·다중 커서).

## 6. 남은 범위

- commands-ui-43·editor-34: `showOrFocusStandaloneColorPicker` 1개(editor-color lane, editor-91). 연결되면 목록 고정 검사에서 지우고 두 행을 complete로 판정. 결정 2 A 비활성 4개(hover verbosity 2·goToLocation·showExcludeOptions)는 그대로 둡니다.
- settings-67: 위 색 선택기가 연결된 뒤 두 측정을 다시 돌려 거절이 (가)·(나)·(다)뿐이면 complete.
- 실기(P12·P23): 실제 클립보드 HTML 쓰기(arboard `set_html`)·붙여넣기, 실제 창에서 Tab 포커스 이동.
- 테스트 부채: inPlaceReplace 강조의 밝은 테마 그리기(픽셀) App 검사 없음(상태 `value_replacements`만 단언). 재현: 밝은 테마로 실행 → ⇧⌘. → 350ms 안 프레임의 2px 테두리 shape. 생략 이유: fixture 기본 테마가 어둡고 테마 전환 fixture 비용. 실행 시점: 테마 fixture를 쓰는 다음 editor 묶음.
- 테스트 부채: 읽기 전용 문서에서 inPlaceReplace·paste 비활성은 registry 단위(`editor_action_ids(is_read_only)`)로만 확인. App 수준 읽기 전용 fixture가 없음.
- 원본 일반 ⌘C의 HTML 동시 기록(4절 7)은 이 묶음 행 밖입니다. 필요하면 editor 영역에 행 등록이 필요합니다.

## 7. 수정(리뷰 반영, 2026-11-30)

### 7.1 판정 변화

| ID | 리뷰 전 | 리뷰 뒤 | 요지 |
| --- | --- | --- | --- |
| editor-92 | complete(근거 부족) | complete | 토큰 공급 결함 수정, App 검사를 토큰 색 span 단언으로 강화(수정 전 실패 확인), 토큰 변환 단위 검사 추가 |
| editor-34·commands-ui-43 | partial | partial | 다중 커서 inPlaceReplace를 원본대로 고침, Tab focus 모드와 AI inline Tab 충돌 고침. 남은 것은 그대로 색 선택기 1개 |
| editor-93·settings-67 | 변화 없음 | 변화 없음 | |

### 7.2 차단 1: 구문 강조 복사가 항상 단색(editor-92) — 실제 결함

- 원인: `SyntaxLease::frame_tokens`(`APP/editor-syntax.rs`)는 `self.syntax.take()?`로 `&mut EditorSyntax`를 꺼내고 되돌리지 않습니다(돌려준 `EditorTokens<'a>`가 그 빌림에 묶임). `editor.show`의 토큰 공급자(`UI/editor_surface.rs` 2391)가 매 프레임 먼저 부르므로, 같은 프레임의 복사 경로(`APP/domains/editor.rs` `show_document`)가 다시 부른 `frame_tokens`는 언제나 None이었고, `editor_rich_copy::html`이 모든 줄을 편집기 전경색 한 span으로 냈습니다.
- 재현: 기존 App 검사 단언을 `>let</span>` span·실제 토큰 스타일 색 포함·서로 다른 color 2개 이상으로 바꾸고 수정 전 코드로 실행 → 실패. 출력은 `<div><span style="color: #cdd6f4;">let value = </span></div>`(편집기 전경색 한 span)였습니다.
- 수정: `SyntaxLease::cached_tokens(&DocumentSnapshot)`를 추가해 첫 호출이 `frame_syntax`에 저장한 토큰을 읽습니다(문서 id·revision·언어가 같을 때만, `frame_kinds`와 같은 조건). 복사 경로는 `frame_tokens` 대신 이것을 씁니다.
- 검사:
  - App `실제_app_구문_강조_복사는_주입_클립보드에_html과_평문을_함께_쓰고_평문_문서는_평문만_쓴다`: Rust 문서의 줄 0 토큰이 정확해질 때까지 프레임을 돌린 뒤 첫 span의 스타일 색(`editor_syntax.tokens` → `styles.style`)을 구하고, 팔레트 복사 결과 HTML에 `>let</span>`, 그 색, 서로 다른 span 색 2개 이상이 있는지 확인합니다. OR 단언은 없앴습니다.
  - 단위 `문서_토큰은_utf16_끝_위치와_스타일로_바뀌고_낡은_revision은_단색으로_돌아간다`(`APP/editor-rich-copy-tests.rs`): `line_tokens`가 바이트 span을 UTF-16 끝 위치로 바꾸고(한글 3바이트 = 1단위) 첫 span 앞 빈칸에 기본 스타일을 넣는지, `html`이 그 토큰으로 span 3개(굵게 포함)를 내는지, revision이 다르면 단색으로 돌아가는지 확인합니다. 같은 파일의 긴 감싸기 문자열은 두 곳에서 쓰여 `MAC_WRAPPER` 상수로 올렸습니다.

### 7.3 차단 2: 여러 커서의 inPlaceReplace(editor-34·commands-ui-43) — 실제 결함

- 원본: `InPlaceReplaceController.run` → `editor.executeCommand` → `Cursor.executeCommand`(MON `editor/common/cursor/cursor.js` 498-507)가 `this._cursors.killSecondaryCursors()`를 먼저 실행합니다. 되돌리기 요소의 이전 커서 상태도 지운 뒤의 한 커서입니다. 값이 없어 일찍 끝나면(`!result`) 보조 커서는 남습니다.
- 재현: `ED/tests/inplace-replace.rs`에 `a = 5;\nb = 7;`, 두 커서(주 커서는 두 번째) 검사를 추가해 수정 전 실행 → 선택이 `[(4, 4), (11, 11)]`로 남아 실패.
- 수정: `ED/inplace-replace.rs` `run`이 바꿀 값을 찾은 뒤 `set_view_state`로 주 선택 하나만 남기고, 그 한 선택으로 `Plan`을 만들어 편집합니다. 그래서 편집 뒤 커서 1개, 되돌리기 뒤에도 커서 1개(원본 이전 커서 상태와 같음)이고, 값이 없으면 아무것도 바꾸지 않습니다. 이 함수의 영어 doc을 이 규칙으로 고쳤습니다. 커서 되돌리기(⌘U) 기록은 `set_view_state`가 한 항목을 넣지만 편집으로 revision이 바뀌면 `CursorMemory::prepare`가 지우므로 남지 않습니다.
- 검사: `여러_커서에서는_원본_execute_command처럼_보조_커서를_지우고_주_커서만_남긴다`(편집 뒤 `[(11, 11)]`·primary 0, 되돌리기 뒤 원문과 `[(11, 11)]`, 값 없는 주 커서는 두 커서 유지).

### 7.4 과대 판정 처리

1. editor-92 complete: 리뷰 지적이 맞았습니다(토큰 공급 경로 미검사). 7.2 수정과 검사 강화로 근거를 다시 맞추고 complete로 둡니다. 대응표 비고도 고쳤습니다.
2. editor-34·commands-ui-43의 "실제 App 검사 5개": 구문 강조 복사 검사가 강조를 증명하지 못했다는 지적이 맞습니다. 7.2로 강화했고 7.5 1의 검사가 더해져 6개입니다.
3. decision:keybinding-unavailable-rows: `Execution::Unavailable` 범위에서 complete이고, `Enablement::WebviewDiagnostics` 명령 2개(`terminal.copyImeDebug`, `app.showPerfSnapshot`)를 결정 (5)의 "실행 경로가 없는 명령"에 넣을지는 메인 확인 전 "해석상 complete"입니다(`2026-11-30-native-lane-commands-actions-decisions.md` 7절, 반환 `needsUserDecision`).

### 7.5 비차단 반영

1. Tab focus 모드와 AI inline 제안: 원본 inline 제안 수락 Tab 키는 `EditorContextKeys.tabMovesFocus.toNegated()` 조건입니다(MON `editor/contrib/inlineCompletions/browser/controller/commands.js` 188·252). `tabMovesFocus`를 보는 contrib은 이것뿐이고 snippet 다음 자리 Tab은 조건이 없어 원본에서도 Tab focus 모드와 무관하게 동작하므로 snippet 경로는 그대로 둡니다. 재현 App 검사 `실제_app_tab_focus_모드의_tab은_원본처럼_ai_inline_제안을_수락하지_않는다`(주입 AI 응답의 ghost가 그려진 뒤 모드를 켜고 Tab)가 수정 전 `let value = ;native_generated`로 실패했습니다. 수정: `APP/editor-completion-provider.rs`에 `moves_focus`(Tab 누름 + `is_tab_focus_mode`)를 두고 `Consumer::defers`의 inline 분기와 `inline_event`가 그때 inline 처리로 넘기지 않습니다. 수정 뒤 통과.
2. `APP/editor-rich-copy.rs`의 문자 코드 `0x3C`·`0x3E`·`0x26`·`0x00`을 `LESS_THAN`·`GREATER_THAN`·`AMPERSAND`·`NULL` 상수로 뺐습니다.
3. `pub(crate)` 항목의 `///` 설명을 지웠습니다: `ValueReplacement`(`APP/domains/editor.rs`), `Request::for_action`(`APP/editor-context-menu.rs`), `Colors.value_replacement`(`APP/editor-highlights.rs`), `Style`·`html`(`APP/editor-rich-copy.rs`). `pub` 항목(`ClipboardHtmlWriter`, UI `toggle_tab_focus_mode`, ED `replacement`·`run` 등)은 공개 API라 남겼습니다.
4. 고치지 않은 것(근거):
   - 공용 파일 충돌 (a): `UI/command-registry.rs`는 이 lane 소유 파일이고 새 분기는 한 덩어리로 붙어 있어 순서를 옮기면 요청 밖 재배치만 늘어납니다. (b) `UNAVAILABLE_EDITOR_ACTIONS`의 `showOrFocusStandaloneColorPicker` 줄은 editor-color lane과 겹치므로 병합 때 그쪽 삭제를 택하면 됩니다. (c) `HostIntegrations` 리터럴 생성은 모두 `APP/host.rs` 안 4곳(126·182·206·229행 근처)뿐이고 이 lane이 모두 채웠습니다. 다른 lane이 새 리터럴을 만들면 병합 뒤 `html_clipboard: clipboard_html_writer(),` 한 줄이 필요합니다. (d) `Colors` 끝 필드는 병합 때 두 줄을 모두 남기면 됩니다.
   - Paste As 포커스: 원본 `CopyPasteController.pasteAs`는 편집기 텍스트 포커스가 있어야 'code-editor' 구현이 돕니다. native 팔레트 경로는 팔레트를 닫은 뒤 활성 편집기에 붙여 넣습니다. 4절 1의 picker 확인과 함께 메인 판단으로 남깁니다(반환 `needsUserDecision`).
     - 갱신(2026-11-30): 메인 채택 결정 (3)으로 닫혔습니다. picker 없이 현재 동작(팔레트 실행 뒤 활성 편집기에 붙여 넣음)을 유지하며, 원본 `pasteAs`도 `clipboardPasteAction` 전에 `this._editor.focus()`를 합니다(MON `copyPasteController.js` 74-80). 4절 1의 picker 확인도 함께 닫혔습니다. 근거 `2026-11-30-native-lane-followups-color-command.md` 7.3.
   - 비활성 행 흐림 가독성·override 있는 Unavailable 행의 아이콘 클릭 검사: decisions 문서 6절 테스트 부채 그대로.
   - inPlaceReplace 강조 수명(revision 변경 시 지움, 닫힌 view 항목 하나가 남을 수 있음): 4절 4 기록대로, 영향 미미.
   - 30 문서 4절 표의 낡은 3행: 메인 정리 대상(decisions 문서 4절 5).

### 7.6 검증(실제 실행)

| 명령(요지, cargo는 모두 `--locked --offline --target-dir …/targets/commands-actions`) | 결과 |
| --- | --- |
| `cargo test … APP --lib -- --test-threads=2 구문_강조_복사는`(수정 전, 강화한 단언) | 1 실패(단색 한 span, 7.2 재현) |
| 같은 명령(수정 뒤) | 1 통과 |
| `cargo test … ED --test inplace-replace -- 여러_커서`(수정 전) | 1 실패(선택 `[(4, 4), (11, 11)]`) |
| `cargo test … ED --test inplace-replace`(수정 뒤) | 6 통과 |
| `cargo test … APP --lib -- --test-threads=2 tab_focus_모드의_tab은 editor_rich_copy`(수정 전) | 5개 중 4 통과·1 실패(Tab이 AI 제안 수락, 7.5 1 재현) |
| `cargo test … APP --lib -- --test-threads=2 tab_focus_모드의_tab은`(수정 뒤) | 1 통과 |
| `cargo test … ED`(전체) | 전부 통과(무시 1은 기존) |
| `cargo test … APP --lib -- --test-threads=2 editor_actions_tests editor_rich_copy ai_completion_tests editor_completion command_dispatch editor_highlights context_menu_tests --skip <휴지통 3개>` | 166 통과 |
| `cargo check … ED --all-targets` | 통과(기존 경고만) |
| `cargo check … APP --all-targets` | 통과(기존 경고만) |
| `cargo check … taide-remote-web --target wasm32-unknown-unknown --lib` | 통과(기존 dead_code 경고만) |
| `cargo fmt … -- --check` ED·APP | ED 통과, APP는 새 검사 1곳 줄바꿈 차이 → 맞춘 뒤 통과 |

UI crate는 이번 수정에서 바뀌지 않아 다시 돌리지 않았습니다. 사용자에게 보이는 문구를 추가하지 않아 `string_audit`도 다시 돌리지 않았습니다.
