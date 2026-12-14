# 닫히는 대화상자의 퇴장 전환이 끝나기 전에 그 아래를 누르면 누름이 버려진다

- 날짜: 2026-12-14
- 대상 검사: `application::domains::git::editor_tests::실제_app_충돌_파일은_영역_배경과_lane을_그리고_해결_비교_대화상자로_정리한다`
- 처음 관찰: CI run 49094642719(커밋 a6f3c010)와 run 49112956437(커밋 bd7c1390), 두 번 모두 `src/application-git-base-tests.rs:149` `phase=Compare Changes`(`until`의 20초 deadline). 세 번의 CI 가운데 두 번 실패한 유일한 검사입니다.
- 분류: 검사 결함(제품 동작은 원본과 같음)
- 수정 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-flaky-shell.md`

## 증상

두 번째 충돌 영역(8행)의 lane을 누른 뒤 해결 대화상자의 `Compare Changes` 버튼이 20초 안에 나타나지 않았습니다. 부하가 없는 로컬과 단독 반복에서는 통과했습니다.

## 원인

검사는 첫 영역의 해결 대화상자에서 `Accept Current Change`를 누른 뒤, 대화상자가 퇴장 전환을 끝내기 전에 그 아래 편집기 gutter를 누릅니다.

- 대화상자 퇴장: `taide-native-ui/src/ui-dialog.rs`의 `Presences` plugin은 닫힌 대화상자를 `CONTENT_TRANSITION_SECONDS`(0.2초, `modal.rs` 18행) 동안 그리고, 그동안 `input_hook`(463~479행)이 `Hidden::filter`(250~277행)로 포인터 누름을 버립니다. 원본 Radix 대화상자가 퇴장 애니메이션 동안 overlay로 아래 클릭을 막는 것과 같은 동작입니다.
- 검사의 시간: git 검사 `frame`(`application-git-base-tests.rs` 119~135행)은 `RawInput::time`을 주지 않으므로 egui 시간은 프레임마다 1/60초씩 갑니다. 퇴장은 12프레임 동안 이어집니다.
- 그 사이의 프레임 수: 수락 뒤 `reparsed` 대기는 제품의 벽시계 디바운스 `REPARSE_DELAY`(150ms, `git-conflict.rs` 7행, `Conflicts::observe` 152~180행)를 기다립니다. 부하가 없으면 한 프레임이 몇 ms라서 150ms 동안 수십 프레임이 지나 퇴장이 끝납니다. 부하가 크면 한 프레임이 수십~수백 ms라서 2~4프레임만 지나고, 퇴장 중인 대화상자가 lane 누름을 버립니다. 누름은 다시 오지 않으므로 대기는 끝나지 않습니다.

## 진단 기록

부하 실행(저우선순위, `--test-threads=16`)에서 이 검사가 실패했을 때 임시 출력은 누름 프레임에 `top_modal_layer`와 누른 위치의 layer가 모두 `taide-git-resolve-conflict` 대화상자였고, 영역은 `[8]`, 줄 위치는 누르기 전과 같았으며, `pending`은 `None`으로 남았음을 보였습니다(QA 문서 2.1절).

## 재현(결정적)

`reparsed` 대기 직전에 한 프레임을 그리고 `REPARSE_DELAY`만큼 멈추면(느린 프레임 주입) 다시 파싱이 첫 대기 프레임에서 끝나 수락부터 lane 누름까지 4프레임 남짓만 지납니다. 고치기 전 3회 모두 CI와 같은 `phase=Compare Changes`로 실패했고, 임시 출력도 부하 실패와 같았습니다. 지연 주입은 확인 뒤 지웠습니다.

## 해결

두 번째 lane을 누르기 전에 `until_dialog_exited`로 대화상자가 물러날 때까지 기다립니다. 같은 검사의 비교 대화상자 뒤 lane 누름(기존 653행 부근)이 이미 쓰는 방식입니다. 같은 파일의 hunk discard 취소 뒤 lane 누름도 고정 12프레임(`settle` 두 번)에 기대어 퇴장 길이와 정확히 같았으므로 같은 대기를 넣었습니다.

## 검증

- 지연 주입 상태로 고친 뒤 3회 통과.
- 단독 30회 반복과 앱 전체 저우선순위 실행 결과는 QA 문서에 적었습니다.

## 남은 위험

- 다른 검사 파일에도 "대화상자 버튼을 누른 뒤 벽시계 대기 하나를 거쳐 그 아래를 누르는" 모양이 있을 수 있습니다. git 검사 파일(editor·changes·commit·graph)은 확인했고 나머지는 QA 문서 테스트 부채에 적었습니다.
