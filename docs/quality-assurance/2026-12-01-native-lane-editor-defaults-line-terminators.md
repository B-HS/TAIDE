# native lane editor-defaults 4/4 (line-terminators) — 비정상 줄 끝 문자 확인(editor-96) 원본 표시 판정

> 작성일: 2026-12-01 · lane `editor-defaults`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/editor-defaults`, 브랜치 `lane/editor-defaults`) · 기준 `docs/handoff/native-completion/11-remaining-editor-preview.md` 3.16 E표 셋째 줄, 메인 채택 결정 4(2026-12-01)
> 대상 ID: editor-96. 앞 묶음 1/4~3/4(message-bubble, observe-inline, selection-dnd)의 미커밋 변경은 그대로 두고 문서만 추가·갱신했습니다. 이 묶음은 제품 코드를 바꾸지 않습니다.

## 1. 대상과 결과 요약

| ID | 묶음 전 | 묶음 뒤 | 요약 |
| --- | --- | --- | --- |
| editor-96 | missing | not-applicable → partial(8절 수정) | 원본 TAIDE(Tauri 2, macOS WKWebView)에서 Monaco의 확인 대화상자는 표시되지 않습니다. 다만 메인 결정 4가 가정한 "표시 없이 false"와 달리 `window.confirm`이 Promise를 돌려줘 Monaco가 이를 승인으로 읽고 LS·PS를 묻지 않고 지웁니다. 이 자동 제거는 통합 결함의 부산물이라 재현하지 않고, 결정 4의 "표시되지 않으면 not-applicable" 분기로 판정했습니다. 재현 여부는 메인 확인 항목으로 남깁니다(5절) |

## 2. 원본 동작 근거(소스 판정)

경로 약어: `MON` = `/Users/hyunseokbyun/development/TAIDE/node_modules/monaco-editor/esm/vs`(설치본 0.56.0, lane `package.json` 57줄과 같음), `REG` = `/Users/hyunseokbyun/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f`, `ROOT` = lane worktree.

### 2.1 Monaco 기여

- 기본값 `unusualLineTerminators: 'prompt'`(`MON/editor/common/config/editorOptions.js` 3405). 원본 TAIDE는 이 옵션을 넘기지 않습니다(`ROOT/src/features/editor/code-editor.tsx` 180-201, 11 문서 930줄 grep).
- `MON/editor/contrib/unusualLineTerminators/browser/unusualLineTerminators.js`
  - 검사 시점: 모델 연결(43-45), undo가 아닌 내용 변경(46-52), 옵션 변경(37-42), 생성(53).
  - `_checkForUnusualLineTerminators`(55-105): `off`면 끝(56), 모델 없음(59), LS·PS 가능성 없음(63), 무시 표시가 있으면 끝(66-70), **읽기 전용이면 끝**(71-74), `auto`면 바로 제거(75-79), 대화상자 표시 중이면 끝(80-84). 그 밖에는 `await this._dialogService.confirm({ title: "Unusual Line Terminators", message: "Detected unusual line terminators", detail: …, primaryButton: "&&Remove Unusual Line Terminators", cancelButton: "Ignore" })`(85-98), `!result.confirmed`면 모델에 무시 표시를 쓰고 끝(99-103), 아니면 `model.removeUnusualLineTerminators(selections)`(104).
- 제거 편집: `MON/editor/common/model/textModel.js` 507-511(`findMatches`로 LS·PS 전부 찾아 `pushEditOperations` 한 번, undo 1단위).

### 2.2 standalone 대화상자 서비스

`MON/editor/standalone/browser/standaloneServices.js` 164-178: `confirm`은 `const confirmed = this.doConfirm(message, detail)`을 **await 없이** 받아 `{ confirmed, checkboxChecked: false }`를 돌려주고, `doConfirm`은 `mainWindow.confirm(messageText)`의 반환값을 그대로 돌려줍니다. `mainWindow`는 `window`입니다(`MON/base/browser/window.js` 14). 즉 Monaco는 `window.confirm`이 동기 boolean을 돌려준다고 가정합니다.

### 2.3 원본 Tauri 앱의 `window.confirm`

1. 원본 앱은 `tauri-plugin-dialog`를 등록합니다(`ROOT/src-tauri/src/lib.rs` 840 `.plugin(tauri_plugin_dialog::init())`, 조건 없음). 잠금 버전은 `ROOT/Cargo.lock` 5038-5040 `tauri-plugin-dialog 2.7.2`(src-tauri는 루트 workspace 멤버, `ROOT/Cargo.toml` 3).
2. 이 플러그인은 Android 밖에서 init 스크립트를 붙입니다(`REG/tauri-plugin-dialog-2.7.2/src/lib.rs` 193-196, 195 `builder.js_init_script(include_str!("init-iife.js"))`). 스크립트(`…/src/init-iife.js` 1줄)는 `window.confirm = async function(i){ return await invoke("plugin:dialog|confirm", { message }) }`로 **덮어씁니다**(`window.alert`도 같은 방식).
3. Tauri 2.11.5(`ROOT/Cargo.lock` 4907-4908)는 모든 플러그인의 init 스크립트를 모든 webview의 초기화 스크립트에 넣습니다(`REG/tauri-2.11.5/src/plugin.rs` 918-922, `src/manager/webview.rs` 131-135·202). 원본 TS는 `window.confirm`을 다시 바꾸지 않습니다(`rg -n "IDialogService|window\.confirm|globalThis\.confirm|\.confirm =|StandaloneServices|unusualLineTerminators" ROOT/src ROOT/index.html` 결과는 `src/shared/lib/lsp/command-relay.ts`·`monaco-internal.d.ts`의 `StandaloneServices` 명령 서비스 조회 4줄뿐).
4. 그 invoke는 어떤 화면도 띄우지 못하고 거절됩니다.
   - 권한: 원본 capability는 `dialog:allow-open`·`dialog:allow-save`만 줍니다(`ROOT/src-tauri/capabilities/main.json` 17-18). `dialog:allow-confirm`은 있어도 `message` 명령의 별칭입니다(`REG/tauri-plugin-dialog-2.7.2/permissions/confirm.toml`). Tauri는 ACL이 없는 플러그인 명령을 실행 전에 거절합니다(`REG/tauri-2.11.5/src/webview/mod.rs` 1823-1851, release 문구 `Command plugin:dialog|confirm not allowed by ACL`).
   - 명령 자체도 없습니다: 플러그인 handler는 `open`·`save`·`message`뿐입니다(`REG/tauri-plugin-dialog-2.7.2/src/lib.rs` 199-203, `src/commands.rs` 121·221·261). ACL을 통과해도 `Command confirm not found`(`webview/mod.rs` 1904-1906)입니다.
   - 거절된 Promise는 아무도 기다리지 않으므로 `unhandledrejection`이 되고, 원본은 이것을 파일 로그로만 보냅니다(`ROOT/src/shared/lib/error-log-forwarding.ts` 91). 사용자 화면 표시는 없습니다.
5. 보조 사실: 플러그인 덮어쓰기가 없더라도 wry 0.55.1(`ROOT/Cargo.lock` 6789-6790)의 `WryWebViewUIDelegate`(`REG/wry-0.55.1/src/wkwebview/class/wry_web_view_ui_delegate.rs` 97-261)는 파일 선택(99)·미디어 권한(126)·새 창(140)만 구현하고 `webView:runJavaScriptConfirmPanelWithMessage:initiatedByFrame:completionHandler:`를 구현하지 않습니다. Apple WKUIDelegate 계약상 이 메서드가 없으면 WKWebView는 화면 없이 취소(false)로 처리합니다. 어느 쪽이든 원본 앱에 확인 대화상자는 뜨지 않습니다.

### 2.4 원본에서 실제로 일어나는 일

- `doConfirm`이 Promise를 돌려주므로 `result.confirmed`는 Promise 객체(참)입니다. `!result.confirmed`가 거짓이라 무시 표시를 쓰지 않고 `removeUnusualLineTerminators`를 실행합니다(2.1의 104줄).
- 결과: **쓰기 가능한** 원본 편집기에서 LS(U+2028)·PS(U+2029)가 든 파일을 열면 대화상자 없이 그 문자들이 버퍼에서 지워집니다(편집 1개, undo 가능). 이 편집은 원본 편집기 변경 콜백(`code-editor.tsx` 211-215)으로 들어갑니다. 무시 표시가 쓰이지 않으므로 undo로 되살려도 다음 일반 편집에서 다시 지워집니다. 읽기 전용 편집기는 71-74줄에서 끝나 그대로입니다.
- 평가: 원본 개발자가 정한 동작이 아닙니다(옵션 미지정 = `prompt` 의도). 플러그인이 동기 `window.confirm`을 비동기 함수로 바꾼 계약 불일치 때문에 Monaco의 `auto` 분기와 같은 결과가 사용자 동의 없이 일어나는 통합 결함입니다.

## 3. 판정과 근거

- **editor-96 = not-applicable.** 메인 결정 4의 분기 "표시되지 않는다면 구현하지 않고 not-applicable"에 해당합니다(2.3: 대화상자가 표시되지 않음).
- 결정 4의 괄호 설명("confirm이 표시 없이 false를 돌려줌")과 실제 기전은 다릅니다(2.4: Promise를 승인으로 읽어 자동 제거). 이 자동 제거는 lane 규칙 "원본 결함은 억지로 재현하지 않음"에 따라 재현하지 않습니다. 재현 여부는 원본과 보이는 결과가 갈리는 결정이므로 메인 확인 항목으로 올렸습니다(5절).
- Monaco 기본 `prompt` 대화상자를 native에 새로 만들지 않습니다. 원본 앱에서 한 번도 보이지 않는 화면이라 "새 기능 추가 금지"에 걸립니다. "소스로 판정할 수 없으면 prompt 구현" 분기는 2.3으로 판정이 됐으므로 해당하지 않습니다.
- native 현재 동작: LS·PS를 일반 문자로 보존합니다. 편집기 버퍼 `ropey`는 `default-features = false, features = ["cr_lines", "simd"]`(`ROOT/native/taide-native-editor/Cargo.toml` 14)라 `unicode_lines`가 꺼져 LS·PS를 줄 끝으로 보지 않습니다(Monaco의 줄 끝도 `\r\n`·`\n`·`\r`뿐이라 같음). 제거·확인 코드는 없습니다(`rg -n -i "u\{2028\}|u\{2029\}|\\u2028|unusual_line|line_separator|LineSeparator" ROOT/native --glob "*.rs" -l` 결과는 CSS·JSON·Emmet·snippet·미리보기·터미널의 다른 용도 파일뿐, 편집 버퍼·적재 경로 없음).

## 4. 구현과 변경 파일

제품 코드 변경 없음. 이 묶음의 변경은 문서뿐입니다.

| 파일 | 변경 |
| --- | --- |
| `docs/quality-assurance/2026-12-01-native-lane-editor-defaults-line-terminators.md` | 이 문서(새 파일) |
| `docs/quality-assurance/2026-10-09-native-function-matrix.md` | editor-96 행만: missing → not-applicable, 비고에 판정 근거 한 줄 |
| `docs/handoff/native-completion/11-remaining-editor-preview.md` | 3.16 E 끝에 "갱신(2026-12-01, line-terminators)" 한 줄 |

## 5. 메인 확인 항목

editor-96의 원본 자동 제거(2.4)를 재현할지. 추천: 재현하지 않음(not-applicable 유지). 근거: 동의 없는 파일 내용 변경이 통합 결함에서 나온 결과이고, native는 LS·PS를 보존해 데이터가 바뀌지 않습니다. 대안(재현)을 고르면 범위는 다음과 같습니다: 편집기 코어에 LS·PS 제거 편집(undo 1단위, 선택 보존), 앱의 문서 연결·undo가 아닌 편집 뒤 검사(읽기 전용 제외, 무시 표시 없음), 실제 App 검사 1개 이상. 행은 그때 missing으로 되돌립니다.

## 6. 검증

이 묶음은 문서만 바꿨으므로 문서 diff 검사 하나만 실행했습니다. cargo 검사는 제품 코드 변경이 없어 실행하지 않았습니다(앞 묶음 1/4~3/4의 검사 결과는 각 QA 문서에 있음).

| 명령 | 결과 |
| --- | --- |
| `git -C ROOT diff --check -- docs/quality-assurance/2026-10-09-native-function-matrix.md docs/handoff/native-completion/11-remaining-editor-preview.md` | 종료 0, 출력 없음 |
| `rg -n "[[:space:]]+$" ROOT/docs/quality-assurance/2026-12-01-native-lane-editor-defaults-line-terminators.md` | 일치 없음(종료 1) |

소스 판정에 쓴 읽기: 2.1~2.4에 적은 파일·줄을 `sed -n`·`grep -n`·`rg -n`·`cat -n`으로 직접 확인했습니다(Monaco 0.56.0 설치본, cargo registry의 `tauri-2.11.5`·`tauri-plugin-dialog-2.7.2`·`wry-0.55.1`).

## 7. 남은 범위

- 코드 작업 없음. 5절 메인 확인 결과에 따라 행이 바뀔 수 있습니다.
- 소스 판정의 남은 위험: WKUIDelegate의 "구현하지 않으면 취소" 동작은 Apple 문서 계약에 기대며 소스로 확인할 수 없습니다. 다만 2.3의 플러그인 덮어쓰기가 먼저 적용되므로 판정에 영향이 없습니다. 원본 편집기에서 제거 편집이 dirty 표시까지 이어지는지는 원본 앱 dirty 추적의 세부라 아래 실기 항목으로 확인합니다.

## 8. 수정(2026-12-01, 리뷰 반영): not-applicable → partial

- 리뷰 판정: 소스 판정(2.1~2.4)은 리뷰어가 직접 확인해 정확하다고 봤습니다. 과대 판정 1건: 원본 앱은 쓰기 가능 편집기에서 LS·PS를 묻지 않고 지우는 **사용자에게 보이는 결과**가 있으므로, 상태 값 not-applicable은 "원본 동작 없음"으로 읽혀 메인이 재현 여부를 정하기 전에 행이 닫힌 것처럼 보입니다.
- 근거 확인: 기능표 1절 정의상 not-applicable은 "웹 기술/내부 지표 전용이거나 사용자 결정으로 범위 밖인 항목"입니다. 메인 결정 4의 not-applicable 분기는 "표시 없이 false = 원본에 보이는 동작 없음"을 전제로 했는데, 2.4절대로 그 전제가 실제 기전(Promise를 승인으로 읽어 자동 제거)과 다릅니다. 그래서 결정 4를 그대로 적용할 수 없고, 메인 확인(5절)이 끝나기 전에는 열린 행이어야 맞습니다.
- 새 판정: **partial**. 원본과 같은 것: 확인 대화상자가 뜨지 않음(native도 대화상자 없음). 남은 것: 원본의 무확인 LS·PS 제거를 재현할지 메인 확인(5절). 추천은 그대로 "재현하지 않음"이며, 메인이 그 추천을 채택하면 결정 근거를 붙여 not-applicable로, 재현을 고르면 5절 범위를 구현해 complete로 닫습니다. 코드 변경은 없습니다.
- 바꾼 문서: 기능표 editor-96 행(상태와 비고), 11 문서 3.16 E 끝 "갱신(2026-12-01, 리뷰 반영)" 한 줄, 이 절.
- 검사: 문서만 바꿔 `git diff --check`로 공백 오류만 확인했습니다(9절).

## 9. 수정 회차 검증

| 명령 | 결과 |
| --- | --- |
| `git -C ROOT diff --check` | 종료 0, 출력 없음(추적 파일 전체) |
| `rg -n "[[:space:]]+$"` lane QA 4개 | 일치 없음 |

## 사용자 실기 확인

- [ ] 원본 Tauri 앱에서 U+2028(LS)이 든 쓰기 가능한 텍스트 파일을 열기. 소스 판정의 기대: 확인 대화상자가 뜨지 않고, 그 문자가 편집기 버퍼에서 사라지며(변경으로 처리), 앱 파일 로그에 `plugin:dialog|confirm` invoke 거절이 `unhandledrejection`으로 한 줄 남습니다. 대화상자가 뜨면 이 판정을 다시 봅니다.
