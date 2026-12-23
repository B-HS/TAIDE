# fix-desktop-33 lsp-followup: 늦은 진단, 뒤집힌 범위, 이름 변경의 범위, 타입 힌트 다시 묻기

> 작성일: 2026-12-23 · lane `fix-desktop-33` 4/4 · 기준 커밋 `edb2c057`(앞 묶음 core·find·widgets의 미커밋 변경 위에서 작업)
> 경로 약어 `APP` = `native/taide-native-app/src`, `CR` = `crates`, `MOCK` = `native/taide-native-app/examples/native-lsp-mock.rs`. 원본 = `TAIDE-lanes/old-taide`(v0.3.0). Monaco는 `node_modules/monaco-editor/esm/vs` 아래의 파일입니다.
> 앞 lane의 근거: `2026-12-22-native-lane-fix-desktop-25-client-capabilities.md` 7·8·10절. 버그 문서: `docs/bug/2026-12-23-native-inlay-hints-never-shown.md`, `docs/bug/2026-12-23-native-rename-stops-halfway.md`

## 1. id별 판정

| id | 판정 | 고친 파일 | 검사 |
| --- | --- | --- | --- |
| l33-diagnostics-after-rename | fixed(순서를 만들어 재현함) | `APP/lsp.rs`(`Reply::Diagnostics.key`), `APP/domains/editor.rs` | 실제 App `실제_app은_이름이_바뀌기_전_uri의_진단을_새_파일에_붙이지_않는다` |
| l33-reversed-range | fixed | `CR/taide-lsp/src/native/protocol.rs` `decode_range` | crate `진단의_null_필드와_뒤집힌_범위와_…` |
| l33-rename-roots | fixed | `APP/lsp_workspace_worker.rs` `apply_in_projects`, `APP/lsp.rs`, `APP/lsp-editor-code-actions.rs`, `APP/lsp-editor-rename.rs`, `APP/editor-rename.rs`, `APP/editor-code-actions.rs` | 실제 App `실제_app의_심볼_이름변경은_서버_root_밖의_…` `…_프로젝트_밖_파일이_있으면_…` `실제_app의_코드_수정은_같은_프로젝트면_…` |
| l33-initialize-test | fixed(검사만 바꿈) | `APP/lsp-capabilities-tests.rs` | `원본이_선언한_능력은_…` `native만_선언한_능력은_…` |
| l33-inlay-hint-refresh | fixed(실제 rust-analyzer로 확인) | `APP/editor-inlay-hints.rs`, `APP/lsp-editor-inlay-hints.rs`, `APP/lsp.rs`, `APP/domains/editor.rs`, `APP/editor-locations.rs` | 실제 App `실제_app의_힌트는_…` 3개, 단위 `editor_inlay_hints::tests` 새 검사 3개와 고친 검사 1개 |

실제 앱 경로: `main.rs` → `NativeApplication` → `domains/editor.rs`의 `poll_lsp`(진단, 새로고침, 힌트 응답)와 `show_document`(스크롤을 보고 힌트를 다시 물음), `lsp.rs` `run`의 `ApplyEditorRename`·`ApplyEditorCodeAction`.

## 2. 원본 근거와 정한 규칙

### 늦은 진단

- 원본은 도착한 순간 그 URI의 모델을 찾아 붙입니다(`lsp/adapters/diagnostics.ts` 95). 이름이 바뀐 뒤에는 옛 URI의 모델이 없어 버려집니다.
- native는 worker가 옛 경로로 문서를 찾고 앱이 문서 번호로 붙이므로, 그 사이에 이름이 바뀌면 새 파일에 붙었습니다. 응답에 worker가 찾은 문서의 key를 싣고, 지금 key와 같을 때만 붙입니다.
- 버전은 앞 lane이 정한 대로 보지 않습니다.

### 뒤집힌 범위

- `editor/common/core/range.js`의 생성자처럼 시작과 끝을 맞바꿉니다. 관련 위치의 범위도 같습니다.
- 여러 줄이 뒤집힌 경우는 원본의 화면과 조금 다릅니다. 원본은 `markerService.js` 178이 끝 줄을 시작 줄로 먼저 당긴 뒤 `markerDecorationsService.js` 141의 `Range.lift`가 맞바꾸므로 시작 줄 하나에만 밑줄이 생깁니다. native는 두 위치 사이 전체에 생깁니다. 이 묶음의 지시(생성자처럼 맞바꿈)를 따랐습니다. 한 줄 안에서 뒤집힌 범위는 원본과 같습니다.

### 이름 변경과 코드 수정의 범위(메인 채택 결정)

| 경로 | 허용 범위 | 밖의 파일이 있을 때 |
| --- | --- | --- |
| F2 이름 변경, 코드 수정 | TAIDE에 열려 있는 프로젝트의 root | 먼저 모든 대상을 검사하고, 하나라도 밖이면 아무것도 바꾸지 않고 "Failed to apply the edit"(`editor.workspaceEditApplyFailed`)를 띄움 |
| 서버가 보내는 `workspace/applyEdit` | 세션의 root(변경 없음) | 그 작업에서 멈추고 앞의 작업은 남김(변경 없음) |
| 저장할 때의 수정 | 변경 없음 | 변경 없음 |

- 원본도 `workspace/applyEdit`에만 세션 root 제한을 둡니다(`workspace-edit-apply-handler.ts` 53-67). 이름 변경과 코드 수정에는 두지 않습니다(`adapters/rename.ts` 34, `adapters/code-action.ts` 107·176).
- 먼저 검사해 전체를 거절하는 것은 원본에 없습니다. 원본은 순서대로 적용하다 막히면 멈춥니다. 메인 결정으로 더 안전한 쪽을 골랐습니다.
- 심볼릭 링크는 실제 경로로 풀어 검사하므로 root 밖을 가리키면 막습니다. 적용할 때도 작업마다 다시 검사합니다.
- `taide` 명령으로 연 프로젝트 밖 파일은 이 두 경로에서 고치지 않습니다. 결정이 "프로젝트의 root"이고 고치기 전에도 막혀 있었습니다. 원본은 이 파일의 저장을 허용합니다.
- 미리 검사하는 것은 경로뿐입니다. 다른 프로젝트로 옮기는 파일 이름 변경, 이미 있는 대상, 복원할 초안이 있는 파일처럼 적용하면서 막히는 경우는 원본처럼 중간에 멈춥니다.

### 타입 힌트

| 규칙 | 근거(`inlayHintsController.js`, `viewModelImpl.js`) |
| --- | --- |
| 세로 스크롤이 바뀔 때마다 25ms를 새로 재고, 멈추면 다시 물음. 묻는 줄이 같아도 물음 | `onDidScrollChange` → `scheduler.schedule()`, 최소 25ms |
| 스크롤하는 동안 앞 요청은 살려 두고, 새로 물을 때 취소함 | `cancellationStore.reset()`이 실행 시점에 있음 |
| 묻는 범위는 보이는 줄에 위아래 한 화면(최소 20줄)과 30줄을 더함 | `getVisibleRangesPlusViewportAboveBelow` 498-506, `_getHintsRanges` |
| 서버의 새로고침은 25ms 뒤에 물음. 이미 예약돼 있으면 무시 | `onDidChangeInlayHints` 처리 |

- 보이는 줄은 편집기가 그린 줄이고 미니맵이 보여 주는 줄도 들어갑니다. 그래서 묻는 범위가 원본보다 넓을 수 있습니다. 좁은 경우는 없습니다.
- `workspace.inlayHint.refreshSupport`는 원본에 없는 선언입니다(메인 채택). 능력 대조 검사의 허용 목록에 이유를 적었습니다.

## 3. 새로 찾아 함께 고친 것

| id | 내용 |
| --- | --- |
| seen-1 | 새로고침을 선언하고 다시 물어도 실제 rust-analyzer에서는 힌트가 나오지 않았습니다. 마지막 새로고침 뒤의 요청에 서버가 `ContentModified`(-32801)로 답하고 더 알리지 않습니다. 세 번 찍어 세 번 모두 같았습니다 |

이 응답을 빈 목록처럼 다루던 것을 고쳤습니다. 보이던 힌트를 남기고 25, 50, 100, 200, 400ms 뒤에 다시 묻습니다. 다섯 번 모두 같으면 멈추고, 다음 스크롤·편집·새로고침에서 다시 시작합니다. 횟수와 간격은 이 묶음이 정한 값입니다. 원본에는 이 처리가 없고 스크롤해야 나옵니다.

rust-analyzer 1.100.0이 표본 프로젝트를 읽는 동안의 순서(임시 로그로 확인하고 지움):

| 순서 | 힌트 요청의 답 |
| --- | --- |
| 파일을 연 직후 | 0개 |
| 첫째 새로고침 뒤 | 0개 |
| 둘째 새로고침 뒤 | null |
| 셋째 새로고침 뒤 | 오류 -32801 |
| 그 뒤에 다시 물음 | 2개 |

## 4. 캡처(실제 rust-analyzer, 배율 1)

시나리오 `parity/lanes/fix-desktop-33/scenarios/l1.json`(`rust.json`에서 필요한 단계만 남김), 표본 `rust-sample/src/main.rs`.

| 장면 | 고치기 전 | 고친 뒤 |
| --- | --- | --- |
| 열고 스크롤하지 않음 | `let total = shapes.iter().map(\|shape\| …`(`shots/w1-idle`, 앞 묶음이 찍음) | `let total: f64 = shapes.iter().map(\|shape: &Box<dyn Shape>\| …`(`shots/l1-idle`) |
| 60px 스크롤 | 같음(메인의 기록) | 같은 힌트(`shots/l1-scroll`) |

고친 뒤의 두 장면은 두 번 찍어 두 번 모두 같았습니다. 힌트가 옅은 색으로 그려지는 것은 PNG에서도 확인했습니다. 원본 캡처는 없습니다.

## 5. 바뀐 기대값

| 검사 | 전 | 후 | 근거 |
| --- | --- | --- | --- |
| crate `진단의_null_필드와_…` | 뒤집힌 범위는 빈 범위 | 맞바꾼 범위 | `range.js` 생성자 |
| 단위 `스크롤_범위는_…` | 위아래 30줄 | 한 화면(최소 20줄) + 30줄 | `viewModelImpl.js` 501 |
| 같은 검사 | 스크롤하자마자 앞 요청을 취소 | 새로 물을 때 취소 | `inlayHintsController.js`의 `cancellationStore.reset()` 자리 |
| 앱 `lsp-editor-rename-tests.rs` | `edits.roots`에 문서가 들어 있음 | 단언을 지움 | 세션 root를 쓰지 않게 되어 필드를 없앰. 범위는 새 실제 App 검사가 봄 |
| `lsp-editor-inlay-hints-tests.rs` 2곳 | 낡은 요청에 빈 응답을 줌 | 낡은 요청에 취소 오류를 줌 | 요청이 낡아 거절되는 것을 보는 자리라 내용은 상관없음 |

## 6. 실패에서 통과까지

| 검사 | 고치기 전 |
| --- | --- |
| crate 뒤집힌 범위 | 5~5로 접힘 |
| 이름이 바뀌기 전 URI의 진단 | 새 파일에 붙음 |
| 이름 변경, 서버 root 밖의 같은 프로젝트 파일 | 현재 파일만 바뀜 |
| 이름 변경, 프로젝트 밖 파일 | 현재 파일이 이미 바뀜 |
| 코드 수정, 같은 프로젝트 | 실패 알림이 뜸 |
| 힌트, 스크롤 | 10초 안에 나오지 않음 |
| 힌트, 서버의 새로고침 | 같음 |
| 힌트, `ContentModified` | 같음(앞의 수정까지 넣은 상태에서) |

- 여덟 개 모두 그 항목의 제품 코드를 고치기 전에 실행했습니다. 진단 검사는 앱이 응답을 꺼내지 않게 멈춘 상태에서 문서의 경로를 바꿔 순서를 만듭니다.
- **구현한 뒤에 쓴 검사**: 힌트 단위 검사 3개. 새 칸과 함수가 있어야 컴파일됩니다.
- 능력 대조 검사는 비교 대상만 `initialize`의 결과로 바꿨습니다. 등록된 모든 서버의 계획으로 돌립니다. 이 변경만으로 실패하는 상태는 없었습니다.
- 심볼릭 링크 경우는 이름 변경 검사의 두 번째 바퀴라 고치기 전 실행에서는 닿지 않았습니다.

## 7. 검증

target은 `TAIDE-lanes/targets/fix-desktop-33`이고 모두 종료 코드 0입니다.

| 명령 | 결과 |
| --- | --- |
| `cargo test` taide-lsp 전체 | 113 통과 |
| 앱 lib `lsp problems diagnostic rename workspace_edit code_action`(`--test-threads=2`, 휴지통 검사 제외) | 168 통과 |
| 앱 lib `startup_tests code_lens inlay_hints semantic_tokens typescript editor_locations string_audit language_feature application_find` | 79 통과 |
| 앱 통합 `lsp` `lsp-recovery` `lsp-workspace` `lsp-workspace-worker` | 4·1·1·3 통과(휴지통 검사 1개 제외) |
| clippy `--all-targets -- -D warnings` | taide-lsp, 앱 기본, 앱 `--features inspection` |
| `cargo fmt -- --check` | taide-lsp, 앱 |

앱 전체 검사와 UI 전체 검사는 이 묶음에서 실행하지 않았습니다. UI crate와 taide-model은 이 묶음에서 바꾸지 않았습니다.

## 8. 남은 것

- 편집한 뒤 800ms에 한 번 더 묻는 원본의 요청(`onDidChangeModelContent`의 `cursor` 예약)은 넣지 않았습니다. 지시 범위 밖이고, native는 편집마다 25ms 뒤에 묻습니다.
- semantic 색, CodeLens, 접기 같은 다른 요청도 `ContentModified`를 받으면 다시 묻지 않습니다. 원본도 같습니다. 이 lane의 rust-analyzer 캡처에서는 색이 나왔습니다.

### 사용자 실기

- [ ] Rust 파일을 열고 기다리면 스크롤하지 않아도 타입 힌트가 나오는지
- [ ] `package.json`이 여럿인 프로젝트에서 F2로 이름을 바꾸면 다른 패키지의 파일도 바뀌는지

### 테스트 부채

| 항목 | 재현 조건 | 생략 이유 | 남은 위험 | 실행 시점 |
| --- | --- | --- | --- | --- |
| 큰 Rust 프로젝트의 힌트 | 읽는 데 수십 초가 걸리는 프로젝트 | 표본이 작음 | 서버가 1초 가까이 `ContentModified`만 보내면 스크롤해야 나옴 | 사용자 실기 때 |
| delete가 섞인 이름 변경의 사전 검사 | 삭제 대상이 프로젝트 밖 | 휴지통 검사 제외 규칙 | 경로 검사는 이름 변경과 같은 함수를 씀 | 메인 병합 게이트 |
