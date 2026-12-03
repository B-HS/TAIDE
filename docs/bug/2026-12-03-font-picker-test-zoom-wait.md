# 설정 글꼴 picker 검사가 열림 확대가 끝나기 직전 프레임에서 실패함

> 발견일: 2026-12-03 · 대상: `native/taide-native-app/src/application-settings-consumers-tests.rs`의 `실제_글꼴_picker는_모노스페이스_필터_검색_시스템기본과_선택을_설정에_반영한다` · 영향: 검사만(제품 동작은 정상)

## 증상

gate-b5 병합 뒤의 병합 게이트(`/Users/hyunseokbyun/development/TAIDE-lanes/logs/gate-1203k`, 다른 lane 3개가 빌드하는 부하 중)에서 앱 lib 검사 1건이 실패했습니다(1466 통과, 1 실패). gate-b5가 바꾼 파일과 무관한 검사입니다.

```
panicked at src/domains/../application-settings-consumers-tests.rs:304:5:
assertion failed: output.shapes.iter().any(|clipped| matches!(&clipped.shape, egui::Shape::LineSegment { points, stroke } if ... && *stroke == egui::Stroke::new(BORDER_WIDTH, tokens.popover_separator)))
```

## 재현

실패 지점 앞에 검색 줄 아래쪽 근처의 선 도형 값을 찍는 임시 출력을 넣고 이 검사만 30회 반복했습니다(임시 출력은 커밋하지 않음).

| 횟수 | 구분선 굵기 | 색 | 검색 필드 높이 | 결과 |
| --- | --- | --- | --- | --- |
| 29 | 1.0 | 기대와 같음 | 35.0 | 통과 |
| 1 | 0.99999595 | 기대와 같음 | 35.0 | 실패 |

## 원인

- picker popover는 150ms 동안 0.95배에서 1.0배로 커집니다(`taide-native-ui/src/tooltip-motion.rs`). 배율은 layer transform으로 적용되고, egui는 layer의 도형을 모을 때 선 굵기에도 배율을 곱합니다.
- 검사는 "열림 확대가 끝남"을 검색 필드 node의 높이가 최종 값과 같아지는 것으로 판단했습니다. node 사각형은 `transform * rect`를 f32로 계산한 값입니다. 화면 아래쪽 좌표(약 3332)에서는 f32 간격이 커서, 배율이 1.0보다 아주 조금 작아도 높이가 정확히 35.0으로 나옵니다.
- 그 프레임에서 대기가 끝나면 구분선 굵기는 `1.0 × 0.99999595`라 `Stroke`의 정확한 비교가 실패합니다. 확대가 끝나기 직전 약 1ms 안에 프레임이 찍혀야 하므로 드물게만 일어나고, 부하로 프레임 간격이 달라지면 걸립니다.

제품 쪽 결함은 아닙니다. 확대 중에 선 굵기가 함께 줄어드는 것은 원본의 `zoom-in-95`와 같은 모습입니다.

## 해결

대기 조건을 실제로 확인하려는 상태로 바꿨습니다. "검색 필드 높이가 최종 값이고, 그 아래에 정확한 굵기·색의 구분선이 있다"가 참이 될 때까지 기다립니다. 따로 있던 단언은 대기 조건으로 들어갔습니다.

- 제한 시간(`DEADLINE` 30초)과 대기 간격은 그대로입니다.
- 구분선이 그려지지 않는 회귀가 생기면 대기가 제한 시간에 걸려 `phase=search row and its separator after the opening zoom`으로 실패합니다.

## 검증

- 수정 뒤 이 검사만 60회 반복: 60회 통과, 실패 0(수정 전에는 30회 중 1회 실패).
- 병합 게이트 `gate-1203l`.

## 남은 위험

같은 방식(변형된 node 크기로 애니메이션 종료를 판단한 뒤 도형 굵기를 정확히 비교)의 검사가 다른 곳에 있을 수 있습니다. 찾아본 범위는 "opening zoom" 문구를 쓰는 곳뿐입니다. UI crate의 대화상자 검사 2곳(`project-group-dialog-tests.rs`, `project-display-dialog-tests.rs`)은 확대 종료를 따로 확인하는 도우미를 씁니다. 같은 증상이 다른 검사에서 나오면 이 문서의 원인을 먼저 의심합니다.
