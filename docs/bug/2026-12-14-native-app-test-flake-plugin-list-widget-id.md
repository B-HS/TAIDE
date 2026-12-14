# 플러그인 목록이 도착한 프레임에 Plugins section 버튼의 egui id가 바뀌어 누름이 버려진다

- 날짜: 2026-12-14
- 대상 검사: `application::domains::settings::settings_plugins_tests::실제_vsix_가져오기는_테마_저장_중복_복사본과_문법_3상태를_원본대로_처리한다`
- 처음 관찰: CI run 49112956437(커밋 bd7c1390), `src/application-settings-plugins-tests.rs:334` `assertion left == right failed, left: 0, right: 1`(`Import from VSIX…` 누름 뒤 파일 선택 요청 0건)
- 분류: 제품 결함(느린 기기에서 사용자도 겪는 경합)
- 수정 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-flaky-shell.md`

## 증상

검사가 `Import from VSIX…` 글자가 그려진 직후 그 자리를 눌렀는데 파일 선택 요청이 생기지 않았습니다. 부하가 없으면 통과했습니다.

## 원인

egui는 누름을 직전 프레임의 위젯 사각형으로 hit test하고, 이번 프레임에서 같은 id로 다시 만들어진 위젯에 `clicked`를 줍니다(`native/vendor/egui-input/src/context.rs` 1713~1725행). 자동 id는 부모 `Ui`의 카운터에서 나오므로, 앞쪽 위젯이 쓰는 카운터 수가 바뀌면 뒤쪽 위젯의 id도 바뀝니다.

`sections_view::plugins`(`native/taide-native-ui/src/settings-sections-view.rs`)는 버튼 줄 앞에 목록 상태에 따라 다른 위젯을 그렸습니다.

- `Status::Pending`: `small`(Label 하나, 카운터 +1)
- `Status::Ready(빈 목록)`·`Failed`: `egui::Frame::show`(`new_child` +1, `allocate_rect` +1, 합계 +2)
- `Status::Ready(목록)`: `plugin_list`(행 수에 따라 다름)

그래서 플러그인 목록 응답이 도착한 프레임에 설치·VSIX 가져오기·새로고침·폴더 버튼의 id가 모두 바뀌고, 그 프레임의 누름은 사라진 옛 id로 가서 버려집니다. 원본은 목록 상태를 `PluginListBody` 한 자식 안에서만 바꾸고 버튼 줄은 그 다음 형제로 두므로(`src/widgets/plugin-manager/plugin-manager.tsx` 50~68행) 목록이 도착해도 버튼 DOM이 그대로이고, 같은 순간의 누름도 받습니다. 키보드 포커스도 같은 이유로 그 순간 버튼을 잃을 수 있습니다.

부하가 없으면 목록 응답이 검사의 누름 프레임보다 먼저 와서 드러나지 않았습니다. Settings section 요청은 한 작업자가 차례로 처리하므로(`domains/settings.rs` `execute_sections`), 실제 PATH를 훑는 LSP 감지가 느린 기기에서는 그 뒤의 Plugins 응답도 늦어집니다.

## 진단 기록

임시 검사에서 LSP 감지 port를 잠가 두었다가 누름 직전에 풀어 Plugins 응답이 누름 프레임에 도착하게 하자 매번 `picks=0`으로 실패했습니다. 임시 출력은 `plugins()` 시작 카운터는 같고 버튼 줄 직전 카운터만 `…365`에서 `…366`으로 바뀌며, VSIX 버튼의 egui id가 바뀌는 것을 보였습니다. Settings 카드 카운터(`sections` scope)는 모든 프레임에서 같았습니다. 임시 검사와 출력은 지웠습니다.

## 재현(결정적)

UI crate 검사 `settings_view::sections_view::tests::plugins_버튼은_목록이_도착한_프레임의_누름도_받는다`는 목록이 `Pending`인 프레임에서 VSIX 버튼 위치를 읽고, 플러그인 응답(빈 목록, 한 개 목록 두 경우)을 넣은 뒤 그 위치를 누릅니다. 고치기 전에는 `plugins=0`(빈 목록)에서 실패했습니다.

## 해결

상태별 블록을 `ui.scope`로 감쌌습니다. `scope`는 내용과 상관없이 부모 카운터를 1만 씁니다(`ui.rs` 2207~2219행, 1268~1279행). 버튼 줄의 id가 목록 상태와 무관해지고, 배치(간격·폭)는 그대로입니다. 같은 파일의 기존 Plugins·VSIX·대화상자 검사 10개와 UI crate 전체가 통과했습니다.

## 검증

- UI 재현 검사: 고친 뒤 통과. UI crate 전체: 고치기 전 1037 통과·1 실패(`snippet-parser` monaco oracle, worktree에 node_modules 없음), 고친 뒤 1038 통과·같은 1 실패.
- 앱 검사 단독 30회 반복과 앱 전체 저우선순위 실행 결과는 QA 문서에 적었습니다.

## 남은 위험

- 같은 파일의 다른 section(CLI, hooks, AI 모델, sync, remote)도 상태별 위젯 뒤에 버튼을 그립니다. 그 버튼들이 같은 순간 누름을 잃는지는 이번 묶음에서 확인하지 않았습니다(QA 문서 테스트 부채).
