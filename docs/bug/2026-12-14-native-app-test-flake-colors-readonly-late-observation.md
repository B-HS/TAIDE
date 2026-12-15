# 색 선택기 읽기 전용 검사: 검사가 store에만 쓴 읽기 전용 표시를 늦게 온 시작 재검사 관찰이 디스크 값으로 되돌린다

- 날짜: 2026-12-14
- 대상 검사: `application::domains::editor::colors_tests::실제_app_읽기_전용_문서는_견본과_선택기를_보이지만_색을_바꿔도_편집하지_않는다`(ci2-colors-readonly)
- 처음 관찰: CI run 49299422210(병합 커밋 6c281fe9), `src/domains/../application-colors-tests.rs:433:5` `left: "a { color: hsl(0, 100%, 50%); }\n", right: "a { color: #ff0000; }\n"`
- 분류: 검사 결함(lane 지시의 후보 마, 낡은 관찰이 뒤늦게 적용됨). 제품에는 읽기 전용 판정이 늦게 도착하는 창이 없습니다(아래 "제품 경로").
- 수정 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-8-ci.md`

## 증상

읽기 전용이어야 할 문서에서 색 선택기의 표현 순환을 누르자 본문이 `#ff0000`에서 `hsl(0, 100%, 50%)`로 바뀌었습니다. 부하가 없는 로컬 실행에서는 통과했습니다.

## 원인

- 검사는 쓰기 가능한 CSS 파일을 연 뒤 `store.retarget_file`로 문서 metadata의 `read_only`만 `true`로 바꿨습니다. 디스크의 파일은 그대로 쓰기 가능합니다.
- 앱은 시작 때 감시자를 복원하고(`native/taide-native-app/src/projects.rs` 67~90행) 붙인 뒤 `AppEvent::FsRescanRequired`를 publish합니다(81~83행). 다음 프레임의 `tick_explorer_search_trees`(`domains/explorer_search.rs` 1290~1314행)가 그 프로젝트의 열린 문서 관찰을 줄 세우고(`queue_project_observations`, `domains/editor.rs` 5609~5624행), `flush_observations`(5626~5662행)가 `ObserveFile`을 보냅니다.
- 관찰 응답(`Reply::ObservedFile`, `domains/editor.rs` 1086~1151행)은 `commit_observation` → `EditorStore::observe_file`(`native/taide-native-editor/src/store.rs` 1104~1157행)로 적용됩니다. 문서가 깨끗하고 내용이 같으면 `metadata = DocumentMetadata::from_opened(&file)`로 디스크 판정을 다시 씁니다(1124~1138행). 디스크 파일이 쓰기 가능하므로 `read_only`가 `false`로 돌아갑니다.
- 부하가 없으면 시작 재검사 관찰은 fixture의 LSP 대기 동안 끝나 검사의 `retarget_file`보다 먼저 적용됩니다. CI처럼 느리면 관찰이 `retarget_file` 뒤에 적용되어 검사가 만든 읽기 전용 표시를 지우고, 색 선택기의 `apply`(`editor-colors.rs` 933~955행)는 적용 시점의 `read_only=false`를 읽어 본문을 바꿉니다.

## 재현(결정적)

임시 검사(지움): 같은 fixture에서 `settle_startup_observations`로 시작 관찰을 먼저 끝낸 뒤 원래 검사처럼 `retarget_file`로 읽기 전용을 표시하고, 시작 복원이 늦게 하는 것과 같은 `FsRescanRequired`를 실제 `services.events`로 publish했습니다. 관찰이 줄 섰다가 끝날 때까지 프레임을 그린 뒤 원래 검사의 견본 클릭·표현 클릭을 그대로 했습니다.

- 임시 출력: `DIAG read_only after late rescan = false`
- 결과: `panicked at src/domains/../application-colors-tests.rs:1010:5: assertion left == right failed, left: "a { color: hsl(0, 100%, 50%); }\n", right: "a { color: #ff0000; }\n"`(CI와 같은 값, 1회 실행 1회 실패)

## 제품 경로(읽기 전용 판정이 늦게 도착하는 창이 있는가)

| 경로 | 판정 시점 | 판정 전 편집 가능 여부 |
| --- | --- | --- |
| 파일 열기 `OpenDocument` → `PreparedDocument::commit_file` → `admit_file_document` | 문서를 만드는 같은 호출에서 `DocumentMetadata::from_opened`(`taide-native-editor/src/document.rs` 109~121행, `store.rs` 604~626행). 판정은 `taide_file::service::open_file`의 `tier == ReadOnly \|\| encoding_lossy`(`crates/taide-file/src/service.rs` 97·115행) | 없음. 문서가 생기기 전에는 탭이 로딩 상태라 편집기 본문이 없습니다 |
| 편집기 키 입력·붙여넣기·IME·색 선택기·서식·이름 바꾸기·코드 작업 | 적용할 때 store의 현재 `snapshot.metadata.read_only`를 읽음(`editor-colors.rs` 939~943행, `domains/editor.rs` 7298·7455행 등) | 위와 같음. 판정은 문서와 함께 들어오므로 "판정 전 문서"가 없습니다 |
| 열린 뒤 디스크 파일이 커지거나 손실 인코딩으로 바뀜 | 감시자 이벤트 → 관찰 응답 적용 | 관찰 전까지는 옛 판정(쓰기 가능)으로 편집됩니다. 원본도 파일 쿼리를 다시 받기 전까지 같습니다. 저장은 `save_snapshot`이 mutation guard 아래에서 디스크를 다시 열어 `read_only`면 거절하므로(`file_sync.rs` 129~134행) 디스크 데이터는 바뀌지 않습니다 |

원본 근거: `src/widgets/editor-pane/editor-pane.tsx` 76행(`useQuery(fileQueryOptions(path))`), 363행(`isPending`이면 빈 `div`), 421행(`readOnly={file.readOnly}`). 원본도 파일 데이터가 도착한 뒤에만 편집기를 그리고 읽기 전용 값은 그 데이터에 함께 들어 있습니다.

## 해결

검사가 읽기 전용을 store에만 표시하지 않고 디스크 자체가 읽기 전용인 파일을 엽니다. fixture setup에서 손실 디코딩되는 바이트(`b"a { color: #ff0000; }\n/* \xff */\n"`)를 쓰므로 문서는 열릴 때부터 `encoding_lossy` 읽기 전용이고, 시작 재검사든 다른 관찰이든 디스크 판정이 같아 읽기 전용이 유지됩니다. 단언은 "읽기 전용으로 열림, 디스크 내용(손실 디코딩한 문자열)과 같음, 표현 클릭 뒤에도 같음"입니다.

`settle_startup_observations`(앞 lane 방식)를 쓰지 않은 이유: 그 helper는 감시자 등록과 mutation guard 해제를 기다린 뒤 관찰이 비었는지 보는데, `attach`가 guard를 놓은 뒤(`projects.rs` 177행)와 `FsRescanRequired` publish(81~83행) 사이에 짧은 창이 남아 그 사이 검사 스레드가 "관찰 없음"을 볼 수 있습니다. 디스크 판정을 읽기 전용으로 만들면 관찰 시점과 무관합니다.

## 검증

- 같은 늦은 재검사 주입을 고친 fixture에 적용한 임시 검사: `DIAG read_only after late rescan = true`, 통과(지움).
- 고친 검사 단독 30회 반복과 앱 lib 전체 실행 결과는 QA 문서에 적었습니다.

## 남은 위험

- 같은 방식(쓰기 가능한 디스크 파일을 열고 store에만 `read_only=true`를 표시)으로 읽기 전용을 흉내 내는 다른 실제 App 검사가 있습니다. 목록은 QA 문서 6절입니다. 시작 재검사 관찰이 표시 뒤에 오면 같은 방식으로 흔들릴 수 있습니다.
