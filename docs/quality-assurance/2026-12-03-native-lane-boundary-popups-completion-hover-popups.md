# boundary-popups lane 2/2 completion-hover-popups: 텍스트 편집기 완성·hover·정의 링크·toolbar·tooltip·스크롤바 그리기의 경계 안 이동 (shell-12, commands-ui-82)

> 작성일: 2026-12-03 · lane `lane/boundary-popups`(worktree `/Users/hyunseokbyun/development/TAIDE-lanes/boundary-popups`, 앞 묶음 1/2의 미커밋 변경 위에서 이어 작업, 미커밋 변경으로 반환) · 근거: 메인 채택 결정(2026-12-03 이 lane 지시 1~7번), `docs/acknowledge/2026-11-30-native-error-boundary-stages.md`, `docs/quality-assurance/2026-12-01-native-lane-boundary-2-root-overlays-verdict.md` 3.3·7.1절, `docs/quality-assurance/2026-12-01-native-lane-boundary-2-tab-contents-b.md` 3~7절, `docs/quality-assurance/2026-11-30-native-lane-boundary-editor-boundary.md`, 앞 묶음 `docs/quality-assurance/2026-12-03-native-lane-boundary-popups-peek-edit-popups.md`(공용 형태 5절)

## 1. 대상과 범위

- 대상 ID: shell-12, commands-ui-82(같은 기능). 이 lane 지점 판정은 두 행 모두 partial입니다(8절).
- 이 묶음에서 끝낸 것: `NativeEditor::show_request_staged`의 적용 단계(그리기 closure가 끝난 뒤)에 남아 있던 그리기를 모두 그 pane의 `(Region::EditorArea, pane)` 경계 안 한 조각(`Rejoin::paint`)으로 옮겼습니다: 스크롤바 fill, inlay hint tooltip, 완성 목록과 상세 패널, inline suggest toolbar, hover·signature, 정의 링크 밑줄·미리보기. 앞 묶음의 AI 편집·이름 바꾸기·코드 동작과 같은 조각입니다. 위젯 조각으로 옮길 수 있는 그리기는 모두 옮겼습니다. 다만 peek 내장 편집기 주변의 찾기 위젯(`editor_find_widget::show`)과 context menu(`editor_context_menu::show`)는 제외입니다. 둘 다 `&mut EditorStore`를 받아 여전히 경계 밖에서 그려지고, `show_request_staged`가 부르는 `locations.paint` → 앱 `render_preview` 안(적용 단계)에 있습니다(3절 2번, 앞 묶음 3.2, 8절). (수정 2026-12-03, 11절)
- 기능표 shell-12·commands-ui-82 행과 `docs/handoff` 영역 문서는 지시대로 고치지 않았습니다(세 lane 병합 뒤 메인이 갱신). 판정 제안은 8절입니다.

## 2. 원본 동작 근거

- 경계 범위: `src/widgets/app-shell/project-shell.tsx` 150-160행의 편집기 영역 `ErrorBoundary`가 pane tree·탭 바·모든 탭 내용·문제 패널을 감쌉니다. Monaco의 suggest widget(상세 포함), inline suggest toolbar, hover·parameter hints, 정의 링크(`GotoDefinitionAtPositionEditorContribution`의 밑줄과 hover), inlay hint tooltip, 스크롤바는 모두 그 편집기 DOM 안에 그려지므로 같은 경계 안입니다.
- 재시도: `src/shared/ui/error-boundary.tsx` 32-126(재시도 = 새 mount). 새 Monaco 인스턴스에는 이전 인스턴스의 suggest·hover·parameter hints·정의 링크가 없고, store(문서·undo)는 남습니다.
- React 경계는 render 오류만 잡고 이벤트 handler 오류는 잡지 않습니다. 원본에서 완성 항목 클릭·toolbar 단추·hover 안 링크는 handler라 뒤따른 render 오류가 되돌리지 않지만, 이 lane은 메인 결정 1·3("클릭처럼 그리는 중에 알게 되는 입력은 효과 값으로 돌려주고 적용 단계가 실행", "한 조각이 panic 하면 그 pass의 다른 조각 출력도 적용하지 않음")을 따릅니다. egui 즉시 모드라 이 클릭이 그리기 호출 안에서 판정되기 때문입니다.

## 3. 조사 표: 적용 단계(현재 코드 기준)

root-overlays-verdict QA 3.3절 형식입니다. "적용 단계"는 `show_request_staged`에서 `stage.paint`가 끝난 뒤입니다. 순서는 코드 순서입니다. "(이번)"은 이 묶음에서 바뀐 행입니다.

| 순서 | 지점 | 입력(경계 밖) | 그리기(경계 안) | 적용(그리기가 끝났을 때만, 경계 밖) | 상태 |
| --- | --- | --- | --- | --- | --- |
| 1 | `ViewWrite` 적용(선택·스크롤·접기·reveal) | | | store 쓰기 | 적용(변경 없음) |
| 2 | peek 바깥 틀·내장 편집기·꼬리(`editor_locations::State::paint`) | 내장 편집기 자신의 입력 단계 | 각 조각 `JoinedBoundary::join` | 내장 편집기 자신의 적용 단계 | 경계 안(앞 묶음). 단 그 안의 앱 `render_preview`가 그리는 찾기 위젯·context menu는 경계 밖(앞 묶음 3.2) |
| 3 | (이번) 스크롤바 fill 목록을 그리는 closure(`paint_scrollbars`) 정의 | | 위젯 조각 첫머리에서 호출 | | 경계 안 |
| 4 | `store.set_display` | | | 표시 cache store 쓰기 | 적용(변경 없음, 그리기 아님) |
| 5 | (이번) 정의 링크 hover 판정과 요청(`editor_definition_link::State::hover`) | 수정자 키+포인터가 가리키는 단어 판정, `clear_link`, `request_at(.., Mode::Hover)`(`&mut EditorStore` 필요) | | | 입력(경계 밖). 그리지 않음 |
| 6 | (이번) 스크롤바 fill(`painter.rect_filled`) | | 위젯 조각 | | 경계 안(주입 지점 없음, 같은 조각) |
| 7 | (이번) inlay hint tooltip(`editor_inlay_hints::show_tooltips`) | | 위젯 조각 | | 경계 안(같은 조각) |
| 8 | AI 편집 미리보기·위젯, 이름 바꾸기, 코드 동작 | | 위젯 조각 | 효과(앞 묶음) | 경계 안(앞 묶음) |
| 9 | (이번) 완성 목록·상세(`editor_completion::State::paint`) | 키 처리(`owns_event`, `begin`, 명령)는 기존 입력 단계 | `&EditorStore`, 위젯 상태(선택 행·스크롤·크기·상세 펼침), 위젯 세션 닫기(`close`) | `State::apply`: 클릭 수락(`provider.accept`, 문서 편집)·상세 안 링크 열기 | 경계 안(주입 지점 `editor.completion`) |
| 10 | (이번) inline suggest toolbar(`editor_inline_suggest_toolbar::show`) | | toolbar 표시 상태(egui 기억) | `toggle_always_shown`, 명령 실행(`completion.command`, inline 수락은 문서 편집) | 경계 안(주입 지점 `editor.inlineSuggestToolbar`) |
| 11 | (이번) hover·signature(`editor_documentation::State::paint`) | 키·명령 처리는 기존 입력 단계(`documentation.input`) | `&EditorStore`, popup 위젯 상태, 위젯 세션(요청·닫기·signature 순환) | 안에서 누른 링크 열기(`open_link`) | 경계 안(주입 지점 `editor.documentation`) |
| 12 | (이번) 정의 링크 밑줄·미리보기(`editor_definition_link::State::paint`) | 5번 | `&EditorStore`, `link_preview` 읽기, 밑줄·tooltip | 없음 | 경계 안(주입 지점 `editor.definitionLink`) |
| 13 | 효과 적용: AI 편집 → 이름 바꾸기 → 코드 동작 → (이번) 완성 → toolbar → 링크 열기 | | | 원래 그리던 순서대로 | 적용 |
| 14 | 돌려준 이벤트 재처리(`body_input`, 이름 바꾸기·코드 동작이 놓은 키) | | | 문서 편집(입력) | (이번) 효과 적용 뒤로 옮김(7절 1). 그리지 않음(`Projection.painter`는 글꼴 측정용) |
| 15 | `InputState` 저장, `EditorOutput` 반환 | | | | 변경 없음 |

적용 단계 전체(`show_request_staged`의 `let Painted { .. } = match painted` 뒤부터 반환까지)를 다시 읽어 `show_request_staged` 본문에서는 `ui.painter()`, `egui::Area`, 위젯 호출이 위젯 조각 밖에 남지 않았음을 확인했습니다. 남은 비그리기 호출은 store 쓰기(1·4번), 입력(5·14번), 효과 적용(13번), 그리고 egui 기억 쓰기(`request_focus`, `request_repaint`, `copy_text`)뿐입니다. 이 확인은 `show_request_staged` 본문 기준입니다. 2번 `locations.paint`가 부르는 앱 `render_preview` 안에서는 peek 내장 편집기의 찾기 위젯과 context menu가 여전히 경계 밖에서 그려집니다(앞 묶음 3.2).

예외: `native-host`가 없는 빌드(remote-web wasm)에는 경계 형태(`EditorBoundary`, `Rejoin`)가 없어 모든 호출자가 Direct이고, 스크롤바 fill은 이전처럼 적용 단계에서 바로 그립니다(`#[cfg(not(feature = "native-host"))] paint_scrollbars(ui)`). 그 빌드에는 peek·popup 위젯도 없습니다.

## 4. 구현

### 4.1 UI crate(`native/taide-native-ui`)

- `src/editor_surface.rs` `show_request_staged` 적용 단계(PaintStage trait와 `show_request_staged` 인자는 그대로)
    - 스크롤바 fill을 closure `paint_scrollbars`로 묶어 위젯 조각(`rejoin.paint`) 첫머리에서 부릅니다. 그리던 순서(peek → 스크롤바 → inlay tooltip → AI 편집 → 이름 바꾸기 → 코드 동작 → 완성 → toolbar → hover·signature → 정의 링크)는 그대로입니다.
    - inlay hint tooltip, 완성 목록과 toolbar, hover·signature, 정의 링크 그리기를 앞 묶음의 위젯 조각 안으로 옮겼습니다. 조각은 위젯마다 출력(focus id, 효과, toolbar 출력, 링크 목록, 오류)을 돌려주고, 끝나지 않으면 `InputState`를 지우고 `Ok(Err(skipped))`로 pass를 끝냅니다(앞 묶음과 같음).
    - 정의 링크는 `State::hover`(입력, 위젯 조각 앞, 경계 밖: 수정자 키+포인터 판정과 `request_at(.., Mode::Hover)`)와 `State::paint`(그리기, 조각 안, `&EditorStore`)로 나눴습니다(5절).
    - 효과 적용: 모든 조각이 끝난 뒤 AI 편집 → 이름 바꾸기 → 코드 동작(앞 묶음) → 완성(`editor_completion::State::apply`: 클릭 수락, 상세 안 링크) → toolbar(`toggle_always_shown`, `completion.command`) → hover 안 링크(`open_link`) 순서입니다. 완성이 수락으로 닫히면 그 목록의 focus id는 넣지 않습니다(이전 `paint`가 빈 목록을 돌려주던 것과 같음).
    - 돌려준 이벤트 재처리(`body_input`)는 위 효과 적용 뒤로 옮겼습니다(7절 1).
- `src/editor-completion.rs`: `PAINT_POINT = "editor.completion"`, `Effect { Accept { token, candidate }, OpenLink(target) }`, `Output { focus_ids, effects }`(`accepts()`), 새 `State::apply`. `State::paint`는 `&EditorStore`를 받고 `Output`을 돌려줍니다. 항목 클릭은 `provider.accept` 대신 `Effect::Accept`를 만들고 그 frame에는 상세 패널을 그리지 않습니다(이전 수락 성공 경로의 early return과 같음). 상세 패널의 markup은 `DeferredLinks`로 감싸 누른 링크를 `Effect::OpenLink`로 돌려줍니다. 주입 지점은 목록을 그린 뒤 반환 직전입니다(목록을 그리지 않는 pass에서는 터지지 않음).
- `src/editor-documentation.rs`: `PAINT_POINT = "editor.documentation"`, `Output { focus_ids, links }`, `DeferredLinks<'a, P>`(`editor_markup::Provider` 구현: `open_link`는 목록에 넣기만 하고 `image_size`·`code`·`image`는 감싼 provider에 넘김). `State::paint`는 `Output`을 돌려주고, `popup`은 `links` 인자로 hover·signature markup을 `DeferredLinks`로 그립니다. 주입 지점은 hover나 signature popup을 그린 pass의 끝입니다.
- `src/editor-definition-link.rs`: `State::hover`(입력)와 `State::paint`(그리기, `Hovered { keyboard, sticky }` 인자)로 나눴습니다. 판정·요청 코드는 이전 `paint` 앞부분 그대로이고, 그리기는 이전 `paint` 뒷부분 그대로입니다. 주입 지점 `editor_locations::LINK_PAINT_POINT`는 밑줄·미리보기를 그린 뒤입니다.
- `src/editor-inline-suggest-toolbar.rs`: `PAINT_POINT = "editor.inlineSuggestToolbar"`, `Output { command, toggle_always }`. `show`가 `Option<Command>` 대신 `Output`을 돌려주고 "Always Show Toolbar"의 `toggle_always_shown` 호출을 적용 단계로 옮겼습니다. 주입 지점은 toolbar를 그린 pass의 끝입니다.
- `src/editor-locations.rs`: `LINK_PAINT_POINT = "editor.definitionLink"`(정의 링크 모듈이 crate 밖에 공개되지 않아 공개 모듈에 둠).

### 4.2 앱(`native/taide-native-app`)

- 소스 변경 없음. `show_document`의 `show_request_bounded` 인자·반환과 provider 서명이 그대로입니다. panic pass의 `discard_editor_region`(`close_pane_widgets`)은 이미 그 pane view의 완성(`editor_completion.close`), AI 인라인 제안(`inline.close`), hover·signature(`editor_documentation.close`), peek와 정의 링크 hover(`editor_locations.close`가 `hovers`도 지움)를 닫습니다. 앱 provider의 host 명령(`documentation_host_commands`, `completion_host_commands`, `location_commands`)은 pass가 끝났을 때만 append되므로 panic pass의 것은 버려집니다.
- `src/application-tab-boundary-tests.rs` 끝에 const 2·helper 3·App 검사 2건을 추가했습니다(6절).

## 5. 이 묶음의 구분(앞 묶음 공용 형태 5.1의 2번 적용)

앞 묶음 5.1의 2번은 "provider 요청·세션 시작과 종료·문서 편집"을 효과로 돌리라고 적었습니다. 이 묶음 위젯에는 다음처럼 나눠 적용했습니다.

| 구분 | 이 묶음의 호출 | 둔 곳 | 근거 |
| --- | --- | --- | --- |
| `&mut EditorStore`가 필요한 동작 | 완성 항목 클릭 수락(`accept`), toolbar의 inline 명령(`completion.command`, 수락은 문서 편집) | 효과 → 적용 단계 | 메인 결정 2(`&mut EditorStore`는 입력·적용 단계) |
| 경계 밖으로 나가는 출력 | 완성 상세·hover 안 링크 열기(`open_link`: http는 `ctx.open_url`이 바로 platform output, file은 host 명령) | 효과 → 적용 단계 | 메인 결정 3·4(panic pass 출력 폐기). http 링크는 지역 목록이 아니어서 그리기 안에서 열면 버릴 수 없음 |
| 창 단위 설정 값 | toolbar "Always Show Toolbar"(`toggle_always_shown`, 원본은 `editor.inlineSuggest.showToolbar` 설정) | 효과 → 적용 단계 | 메인 결정 1(설정은 공유 상태) |
| 수정자 키+포인터가 가리키는 정의 링크 요청 | `clear_link`, `request_at(.., Mode::Hover)` | 입력(위젯 조각 앞, 경계 밖) | `request_at`이 `&mut EditorStore`를 받음(GoTo·Peek 모드는 선택을 옮김). 효과로 미루면 같은 frame 밑줄이 한 frame 늦어져 기존 검사 `sticky_definition_고정_줄의_정의_밑줄은_실제_표시_줄에서_그려지고_해제된다`가 실패함(실행해 확인, 결정 6·7). 원본 Monaco도 mouse move·키 이벤트 handler에서 요청을 시작함(`goToDefinitionAtPosition.js` 50-51행 `onMouseMoveOrRelevantKeyDown` → `startFindDefinitionFromMouse`) |
| 위젯 표시 상태 | 선택 행·스크롤·크기·상세 펼침(egui 기억), toolbar 표시 상태, hover popup 크기·스크롤 | 그리기 안 | 메인 결정 1·4(view 소유 상태, egui 기억) |
| 위젯 세션 열고 닫기와 그 세션을 채우는 조회 | 완성 `close`, hover·signature `request`·`close`·`cycle`, 정의 링크 `link_preview`(preload 명령은 지역 목록) | 그리기 안(provider view 상태 예외) | 메인 결정 4가 위젯 세션을 view 소유 상태로 두고 panic pass에 새 mount로 만든다고 정함. editor-boundary QA 37행과 같은 규칙(그리기 단계의 `&mut self` provider가 바꾸는 문제 위젯·AI 편집 세션을 discard가 닫음). 앱 discard가 이 세션을 모두 닫고, 닫힌 세션의 늦은 응답은 token으로 버려짐 |

앞 묶음이 이름 바꾸기 취소·코드 동작 열기·닫기까지 효과로 돌린 것과 다른 이유: 그 세션들은 적용 중 상태(workspace edit 적용)를 가지며 discard가 적용 중인 것을 닫지 않습니다. 이 묶음의 위젯 세션은 문서를 바꾸지 않습니다. 또 hover·signature의 요청·닫기는 같은 그리기 안의 `current` 읽기와 섞여 있어, 효과로 미루면 동기 응답 provider(UI 검사 가짜)에서 표시가 한 frame 늦어집니다(결정 6·7).

## 6. 검증

명령은 모두 `--locked --offline --target-dir /Users/hyunseokbyun/development/TAIDE-lanes/targets/boundary-popups`를 붙였습니다(아래 표에서는 생략). 경로 `…`는 `/Users/hyunseokbyun/development/TAIDE-lanes/boundary-popups`입니다.

| 명령 | 결과 |
| --- | --- |
| UI `cargo check --quiet --manifest-path …/native/taide-native-ui/Cargo.toml --all-targets --features native-host,inspection`(구현 직후, 최종 코드) | 둘 다 통과. 경고는 손대지 않은 파일의 기존 것(`tests/workbench.rs` 2248 `unused_mut`, vendor `EPSILON`, editor `fetch_update`) |
| UI `cargo test --features native-host,inspection --test editor-boundary-popups -- --test-threads=2`(첫 실행) | 컴파일 실패 1회: vendored egui의 `RawInput`에 `modifiers` 필드가 없음. 검사가 `Event::ModifiersChanged`로 수정자 키를 보내도록 고침. 다음 실행 9 중 8 통과, hover 검사 1 실패: popup `Area`의 첫 frame(크기 측정 pass)은 글자를 그리지 않아 hover 글자 단언이 실패(검사 설계 문제). 한 frame 더 그린 뒤 단언하도록 고쳐 통과 |
| UI 넓은 회귀 `cargo test --features native-host,inspection --lib --test editor-boundary-popups --test editor-boundary --test editor-rename --test editor-code-actions --test editor-locations --test editor-completion --test editor_surface --test diff-view --test workbench --test editor-documentation --test editor-inlay-hints --test editor-code-lenses -- --test-threads=2`(첫 실행) | `editor-locations`의 기존 검사 `sticky_definition_고정_줄의_정의_밑줄은_실제_표시_줄에서_그려지고_해제된다` 1 실패: 정의 링크 hover 요청을 처음에는 효과(적용 단계)로 미뤄 같은 frame 밑줄이 한 frame 늦어짐. 기대값을 바꾸지 않고 요청을 입력(`State::hover`, 위젯 조각 앞)으로 옮김(5절). 그 뒤 `--test editor-locations --test editor-boundary-popups` 15+9 통과 |
| UI 넓은 회귀(같은 명령, 정의 링크 수정 뒤, rustfmt 줄바꿈 정리 뒤 최종 코드로 다시) | 607 통과, 실패 0: lib 322, diff-view 36, editor-boundary 5, editor-boundary-popups 9(새 4), editor-code-actions 13, editor-code-lenses 4, editor-completion 36, editor-documentation 14, editor-inlay-hints 3, editor-locations 15, editor-rename 6, editor_surface 88, workbench 56. `snippet-parser`·`snippet-session`(worktree에 node_modules 없음)은 이 묶음 변경과 무관해 넣지 않음 |
| remote-web `cargo check --quiet --manifest-path …/native/taide-remote-web/Cargo.toml --target wasm32-unknown-unknown --lib` | 통과(UI crate를 `default-features = false`로 써서 `native-host` 없는 경로, 즉 `#[cfg(not(feature = "native-host"))] paint_scrollbars(ui)`를 컴파일함. 경고는 remote-web 소스의 기존 것) |
| remote-web `cargo check --quiet --manifest-path …/native/taide-remote-web/Cargo.toml --tests --features inspection` | 통과(UI crate 진단 없음) |
| `cargo fmt --manifest-path …/native/taide-native-ui/Cargo.toml -- --check`, 앱 같은 명령 | 처음에는 새 코드의 줄바꿈 차이(UI 5곳, 앱 1곳)를 rustfmt 출력대로 Edit로 고친 뒤 둘 다 통과 |
| 앱 `cargo check --quiet --all-targets` | 통과, 경고는 기존 것(`editor-code-actions.rs` `is_applying`, `zen.rs` 543, `application-inlay-hints-tests.rs` 287, deprecated `fetch_update`, vendor) |
| 앱 lib `-- --test-threads=2 실제_app은_완성_목록_그리기_panic 실제_app은_hover_그리기_panic`(첫 실행) | 2 통과 |
| 앱 lib `-- --test-threads=2 tab_boundary_tests editor_boundary_tests error_boundary string_audit locations rename code_actions ai_edit css_tests symbol_location completion peek hover documentation inline_suggest definition inlay`, 휴지통 검사 3개 `--skip`(최종 코드) | 316 통과, 실패 0(68.66s). 새 App 2건, 앞 묶음 App 2건, 기존 경계 App 검사, `string_audit`, 완성·hover·정의·peek·rename·code action·AI 편집·inlay·CSS 내장 서비스 검사 포함. 새 사용자 문구 없음 |

새 검사:

1. UI `완성_목록_그리기_panic은_경계를_fallback으로_바꾸고_그_pass의_클릭_수락을_버리며_재시도_뒤_목록이_없다`: `show_request_bounded`로 그린 편집기에 수동 완성 목록(후보 2개, 가짜 provider의 `accept`는 문서를 실제로 편집함)을 열고, 첫 행 클릭 frame에 `inject_paint_panic_at(.., editor_completion::PAINT_POINT)` → 그 frame 마지막 pass가 fallback, `is_fallback_shown`, 원본 문서 revision·본문 그대로, `accept` 호출 없음. 하네스가 셸처럼 실패한 경계에서 세션을 닫고(앱 `discard_editor_region`과 같은 자리), 다음 frame에 fallback 문구, 재시도 뒤 편집기가 다시 그려지고 목록 geometry·focus id가 없으며 undo할 것이 없음. 대조군: 다시 연 목록의 같은 클릭은 `accept`를 부르고 문서가 바뀜.
2. UI `hover_그리기_panic은_경계를_fallback으로_바꾸고_재시도_뒤_hover가_없다`: `documentation_commands`의 `ShowHover`로 keyboard hover를 연 뒤(hover geometry와 글자 확인) `editor.documentation` 주입 → fallback, 문서 그대로, 재시도 뒤 hover geometry·글자 없음, 새 hover 요청 없음.
3. UI `정의_링크_그리기_panic은_경계를_fallback으로_바꾸고_그_hover_요청은_입력처럼_남는다`: 이름 위에 포인터를 두고 `ModifiersChanged`(Cmd/Ctrl) frame에 `editor.definitionLink` 주입 → 밑줄을 그린 뒤 panic해 fallback, 문서 그대로. 그 frame의 `request_at(.., Mode::Hover)`는 위젯 조각 앞 입력이라 1번 남음(입력 단계 규칙), 수정자 키를 놓은 뒤 추가 요청 없음.
4. UI `inline_suggest_toolbar_그리기_panic은_경계를_fallback으로_바꾸고_그_pass의_명령을_버리며_재시도_뒤_toolbar가_없다`: "Always Show Toolbar"를 켜고 inline ghost가 있는 편집기에서 toolbar "Accept" 클릭 frame에 `editor.inlineSuggestToolbar` 주입 → `inline_command` 호출 없음, 재시도 뒤 toolbar 없음. 대조군: 다시 보인 toolbar의 같은 클릭은 `CommitInline`을 실행.
5. App `실제_app은_완성_목록_그리기_panic을_그_pane만_fallback으로_바꾸고_문서를_유지하며_재시도_뒤_목록을_다시_열지_않는다`: 왼쪽 `left.scss`의 `mar|gin`에서 `DocumentEdit::Completion(Trigger)`로 내장 SCSS 완성 목록을 열고(요청 완료까지 대기 뒤 한 frame 더), `editor.completion` 주입 → 왼쪽 pane만 fallback(오른쪽 편집기·탐색기 행·상태 표시줄 문제 토글 유지, `assert_left_fallback`), 완성 세션 닫힘(`editor_completion.request` 없음), 문서 그대로. 재시도 뒤 본문 다시 mount, 4 frame 동안 세션 없음, 문서 그대로.
6. App `실제_app은_hover_그리기_panic을_그_pane만_fallback으로_바꾸고_문서를_유지하며_재시도_뒤_hover를_다시_열지_않는다`: 같은 고정물에서 `DocumentEdit::Documentation(ShowHover)`로 `margin` 속성 hover를 열고(내장 CSS 서비스의 payload 도착까지 대기 뒤 한 frame 더) `editor.documentation` 주입 → 5와 같은 단언(hover 세션 `editor_documentation.request(.., Hover)` 없음).

LSP mock 대신 내장 SCSS 서비스의 완성·hover를 썼습니다(외부 서버 기동 없이 같은 `editor_completion`·`editor_documentation` 앱 provider 경로).

실제 앱 경로: `main.rs` → `NativeApplication` → `show_window`의 `NativeShell::show` → `pane_tree` leaf → `begin_editor_region` → `tab_content` → `show_document` → `NativeEditor::show_request_bounded` → `show_request_staged`(적용 단계의 위젯 조각) → `Rejoin::paint` → `JoinedBoundary::join` → `error_boundary::catch_outside(EditorArea, pane)`, panic이면 셸의 `discard_editor_region`. App 검사 5·6이 `eframe::App::ui`로 이 경로를 실행합니다.

실패 검사 먼저: 검사와 구현을 같은 묶음에서 썼고 구현을 끄는 편집은 규칙상 하지 않았습니다. 구현 전 코드에서는 이 위젯들이 `stage.paint`와 앞 묶음 위젯 조각이 끝난 뒤(어느 경계도 실행 중이 아님) 그려져 `active_boundary()`가 `None`이므로 이름 붙은 주입이 터지지 않아 검사 1~6이 fallback 단언에서 실패하고, 실제 panic이면 앱 종료입니다. 또 완성 수락과 toolbar 명령은 위젯 함수 안(주입 지점보다 앞)에서 실행됐으므로 검사 1·4의 폐기 단언도 실패합니다. 새 API(`PAINT_POINT` 4개)가 없어 컴파일되지도 않습니다(코드로 확인, 실행하지 않음).

성능: panic이 없을 때 더한 비용은 없습니다. 위젯 조각(`catch_outside` 1번)은 앞 묶음에 이미 있고 이 묶음은 그 안에 호출을 더했을 뿐입니다. 더한 값은 작은 출력(효과 목록, 링크 목록, toolbar 출력, `Hovered`)이고 문서 본문·후보 목록 복제는 없습니다. 같은 frame 반영: 키 입력은 지금처럼 입력 단계에서 적용되고, 위젯은 같은 frame에 그려집니다. 정의 링크 밑줄도 같은 frame입니다(기존 검사로 확인).

## 7. 원본과 다르게 둔 점(근거)

1. 효과 적용과 돌려준 키 재처리의 순서: 이전에는 이름 바꾸기·코드 동작 효과 → 돌려준 키 재처리(`body_input`) → 완성 그리기·클릭 수락 → toolbar 명령 → hover → 정의 링크 순서로 그리기와 적용이 섞여 있었습니다. 이제 모든 위젯을 그린 뒤 AI 편집 → 이름 바꾸기 → 코드 동작 → 완성 → toolbar → hover 링크 효과를 적용하고 마지막에 돌려준 키를 재처리합니다. 메인 결정 3(한 조각이 panic이면 그 pass의 다른 조각 출력도 적용하지 않음) 때문에 그리기를 모두 효과 앞에 두어야 하기 때문입니다. 차이가 나는 경우는 이름 바꾸기 입력이나 코드 동작 메뉴가 끝나는 frame에 뒤따른 키가 같은 frame에 있을 때뿐이고, 그 frame의 완성·hover 그리기는 키 재처리 전 상태를 읽어 다음 frame(재처리가 `request_repaint`를 부름)에 맞춰집니다. 같은 상태에서 정한 효과(완성 클릭 수락 등)는 키 재처리 전에 끝내 낡은 효과가 새 상태에 적용되지 않게 했습니다. 이름 바꾸기 입력이 열려 있으면 본문이 focus를 잃어 완성 `begin`이 목록을 닫으므로 그 frame에 완성 목록은 보통 없습니다. 기존 UI·앱 검사 결과는 그대로입니다(6절).
2. 완성 항목 클릭: 이전에는 클릭 frame에 바로 `accept`했고 성공하면 상세 패널을 그리지 않았으며 실패하면 그렸습니다. 이제 클릭 frame에는 상세 패널을 그리지 않고 수락은 적용 단계에서 합니다. 수락이 실패하는 드문 경우(token 불일치 등) 그 frame만 상세 패널이 빠지고 다음 frame에 다시 그려집니다. focus id는 이전과 같습니다(수락 성공이면 목록 id를 넣지 않음).
3. inline suggest toolbar의 ghost 판정: 이전에는 같은 frame에 완성 수락이 끝난 뒤 `provider.current`가 비어 toolbar가 ghost를 받았습니다. 이제 그 pass에 클릭 수락 효과가 있으면 닫힌 것으로 봅니다(`Output::accepts`, 수락 성공 경로와 같음).
4. 정의 링크 hover 요청의 위치: 그리기 중간에서 위젯 조각 앞의 입력(경계 밖)으로 옮겼습니다(5절). 위젯 조각이 panic해도 그 pass의 hover 요청은 입력처럼 남고, discard(`editor_locations.close`)가 그 hover 세션을 지웁니다. 원본도 이벤트 handler가 요청을 시작합니다. 요청 시점은 같은 frame 안에서 완성·hover 그리기보다 앞으로 왔고, hover의 `definition_active`가 읽는 `keyboard_link`는 키보드 요청만 보므로(앱 `editor-locations.rs` 1245-1254행) 결과가 같습니다.
5. markup 링크 열기(완성 상세·hover·signature): 이전에는 클릭한 그리기 호출 안에서 열렸고, 이제 그 pass가 끝났을 때 적용 단계가 엽니다(같은 frame). `editor_markup::show`와 provider trait 서명은 바꾸지 않고 `DeferredLinks`로 감쌌습니다.

## 8. 판정 제안과 남은 범위

- 이 lane 지점 판정: shell-12, commands-ui-82 모두 partial. 텍스트 편집기 `show_request_staged` 적용 단계의 그리기 가운데 위젯 조각으로 옮길 수 있는 것은 이 묶음으로 모두 옮겼습니다(3절). peek 안 찾기 위젯·context menu는 제외입니다(적용 단계의 `locations.paint` → 앱 `render_preview` 안, `&mut EditorStore`, 경계 밖). 남은 그리기 단계 지점은 이 lane 범위의 peek 안 찾기 위젯·context menu(앞 묶음 3.2, boundary-chrome 형태가 정해진 뒤)와 다른 두 lane 범위(텍스트 편집기 주변 chrome, Diff·ClaudeDiff·파일 이력 diff 본문)입니다.
- 판정 제안(메인 병합 뒤 갱신용): boundary-chrome·boundary-diff가 끝나고 peek 안 찾기 위젯·context menu를 chrome 형태로 옮기면, 남는 것은 `uncaught`·tick·입력·host 처리와 정의 링크 hover 요청(입력), 중첩 편집기 자신의 적용 단계(앞 묶음 7절 3)뿐이어서 complete 후보입니다. 메인이 기능표를 고칠 때는 이 문장(peek 안 찾기 위젯·context menu를 조건에 넣은 표현)을 기준으로 삼습니다. 앞 묶음 8절의 판정 제안도 같은 조건으로 고쳤습니다(앞 묶음 11절).
- 기능표 비고에 넣을 요약: "2026-12-03 boundary-popups 2/2(completion-hover-popups): 텍스트 편집기 적용 단계의 남은 그리기(스크롤바 fill, inlay hint tooltip, 완성 목록·상세, inline suggest toolbar, hover·signature, 정의 링크 밑줄·미리보기)를 pane 편집기 영역 경계의 위젯 조각으로 옮김. 완성 클릭 수락·toolbar 명령·'Always Show Toolbar'·markup 링크 열기는 효과 값으로 적용 단계에서 실행, 정의 링크 hover 요청은 입력(경계 밖)으로 분리, 위젯 세션 열고 닫기는 view 소유 상태로 그리기 안(discard가 닫음). 주입 지점 `editor.completion`·`editor.documentation`·`editor.definitionLink`·`editor.inlineSuggestToolbar`. 검사: UI 4건(완성 클릭 수락 폐기와 대조군, hover, 정의 링크, toolbar 명령 폐기와 대조군), 실제 App 2건(완성 목록·hover 그리기 panic → 그 pane만 fallback, 문서 유지, 재시도 뒤 위젯 닫힘). partial 유지, 남은 것: peek 안 찾기 위젯·context menu, boundary-chrome·boundary-diff 범위. QA `2026-12-03-native-lane-boundary-popups-completion-hover-popups.md`."

## 9. 테스트 부채

1. 스크롤바 fill·inlay hint tooltip 전용 주입 지점 없음: 같은 위젯 조각(같은 `catch_outside` 호출) 안이라, 다른 위젯 주입 검사가 조각 전체의 출력 폐기와 fallback을 확인합니다. 위험: 낮음. 시점: 둘 중 하나에 그리기 논리를 더할 때.
2. signature help 검사 없음: hover와 같은 `documentation.paint`·`popup` 경로이고 주입 지점도 signature popup이 보일 때 터집니다. 위험: 낮음. 시점: signature 위젯을 다시 다룰 때.
3. 같은 frame에 돌려준 키와 완성·hover가 함께 있는 경우(7절 1)의 검사 없음. 조건: 코드 동작 메뉴가 Enter로 끝나고 같은 frame에 글자가 이어지며 hover가 보임. 위험: 그 frame의 hover가 키 재처리 전 위치에 한 frame 그려짐. 시점: 사용자 보고가 있거나 두 위젯을 함께 다루는 묶음.
4. markup 링크 클릭의 panic pass 폐기 검사 없음: 링크가 같은 frame에 열리는지는 기존 UI 검사(`editor-documentation.rs`의 이미지 링크 검사 등, 6절 회귀 실행에 포함)가 확인하고, 폐기는 위젯 조각이 실패하면 그 조각의 출력 전체를 버리는 같은 구조(완성 클릭·toolbar 검사가 확인)로 보장됩니다. 위험: 낮음. 시점: markup 링크 경로를 바꿀 때.
5. inline suggest toolbar·정의 링크의 실제 App 검사 없음: AI 인라인 제안 대역과 LSP 정의 고정물이 필요해 UI 검사(4·3)만 두었습니다. 앱 discard는 AI 인라인 제안(`inline.close`)과 정의 링크 hover(`editor_locations.close`)를 이미 닫습니다. 위험: 낮음. 시점: AI 인라인 제안 App 고정물을 쓰는 묶음.
6. 앞 묶음 부채 1(AI 편집·코드 동작의 실제 App 검사)은 이번에도 두지 않았습니다(같은 이유: AI 응답 대역과 LSP 코드 동작 고정물). 완성·hover App 검사가 같은 위젯 조각·discard 경로를 실제 App에서 확인합니다.

## 10. 병합 주의

| 파일 | 함수·항목 | 바뀐 것과 이유 |
| --- | --- | --- |
| `native/taide-native-ui/src/editor_surface.rs` | `show_request_staged` 적용 단계 | 인자 목록과 `PaintStage` trait 그대로. 스크롤바 fill closure, `definition_link.hover` 호출, 위젯 조각 확장(스크롤바·inlay tooltip·완성·toolbar·hover·정의 링크), 효과 적용 블록 추가, `body_input` 재처리 블록을 효과 뒤로 이동. boundary-diff가 PaintStage 정의부(987~1041행 부근)에 더하는 구현과 겹치지 않음 |
| `native/taide-native-ui/src/editor-completion.rs` | `State::paint`, 새 `State::apply`, `Effect`, `Output`, `PAINT_POINT` | `paint`가 `&EditorStore`를 받고 `Output` 반환(이전 `Vec<Id>`). 호출자는 `editor_surface.rs` 하나 |
| `native/taide-native-ui/src/editor-documentation.rs` | `State::paint`, `popup`, 새 `Output`, `DeferredLinks`, `PAINT_POINT` | `paint` 반환 `Output`(이전 `Vec<Id>`), `popup`에 `links` 인자. `DeferredLinks`는 `pub(crate)`라 boundary-chrome이 Markdown 미리보기 링크를 미룰 때도 쓸 수 있음 |
| `native/taide-native-ui/src/editor-definition-link.rs` | `State::paint` → `State::hover` + `State::paint`, 새 `Hovered` | 판정·요청(입력)과 그리기 분리. 호출자는 `editor_surface.rs` 하나 |
| `native/taide-native-ui/src/editor-inline-suggest-toolbar.rs` | `show`, 새 `Output`, `PAINT_POINT` | 반환 `Output`(이전 `Option<Command>`), `toggle_always_shown` 호출을 호출자로 이동. 공개 함수 `toggle_always_shown`·`is_always_shown`·`inspect`는 그대로 |
| `native/taide-native-ui/src/editor-locations.rs` | `LINK_PAINT_POINT` | 상수 추가만(앞 묶음 변경과 같은 파일) |
| `native/taide-native-ui/tests/editor-boundary-popups.rs` | lane 전용 UI 검사 | 가짜 provider 확장(완성 목록·inline ghost·hover·정의 링크), `Drawn.passes`가 `Shown`(focus id, body id, geometry, 완성·hover geometry)을 담도록 바꿈, 검사 4건 추가 |
| `native/taide-native-app/src/application-tab-boundary-tests.rs` | 파일 끝 | const 2(`SCSS_PROPERTY`, `SCSS_PROPERTY_PREFIX`)·helper 3(`scss_completion_open`, `scss_hover_open`, `assert_scss_widget_panic`)·검사 2건을 끝에 추가만. 기존 helper는 바꾸지 않음 |
| 앱 소스 | 없음 | `show_document`(boundary-chrome 범위)와 provider 서명을 바꾸지 않음 |

## 11. 수정(2026-12-03, lane 리뷰 반영)

리뷰의 차단 항목은 없었습니다. 이 문서에 대한 과대 판정 1건을 고쳤습니다. 코드 수정과 검증은 앞 묶음 문서 11절에 함께 적었습니다.

1. 과대 판정: 처음에는 1절에 "native-host 빌드의 적용 단계에는 그리기 호출이 남지 않습니다", 8절에 "`show_request_staged`의 적용 단계 그리기는 이 묶음으로 모두 경계 안"이라고 썼습니다. 같은 문서 8절이 peek 안 찾기 위젯·context menu를 남은 것으로 적고 있어 서로 모순이었습니다. 이 두 위젯은 `show_request_staged`가 적용 단계에서 부르는 `locations.paint` → 앱 `render_preview` 안에서 `&mut EditorStore`로 그려지고, panic하면 경계가 잡지 못해 앱이 종료됩니다(이전과 같은 동작, 회귀 아님). 1절·3절(2번 행과 표 아래 확인 문단)·8절을 "위젯 조각으로 옮길 수 있는 그리기는 모두 옮김, peek 안 찾기 위젯·context menu는 제외"로 고쳤습니다. 판정(shell-12·commands-ui-82 partial)은 그대로입니다.
2. 판정 제안의 기준: 메인이 기능표를 고칠 때는 이 문서 8절의 판정 제안을 기준으로 삼습니다. 이 표현은 peek 안 찾기 위젯·context menu를 complete 후보 조건에 넣었습니다. 앞 묶음 8절도 같은 조건으로 고쳤습니다.
3. 함께 반영한 비차단 항목(앞 묶음 11.2·11.3): 앱 `render_preview`에서 highlight·참조 테두리 그림을 명령 append·consumer 호출보다 앞으로 옮겼습니다. 그 그림이나 내장 편집기 그리기가 실패한 pass에서도 대상 문서 변경 보고는 남깁니다. 검사 1건을 추가했습니다. 비공개 항목의 `///`도 지웠습니다(이 묶음 파일 `application-tab-boundary-tests.rs`의 `assert_scss_widget_panic`, UI `tests/editor-boundary-popups.rs`의 `Completion::open`·`Shown`·`Drawn`·`panic_and_retry` 포함).
4. 기능표 비고 요약(8절)의 "남은 것"은 그대로 맞습니다: peek 안 찾기 위젯·context menu, boundary-chrome·boundary-diff 범위.
