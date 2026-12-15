# 실제 App의 unicode hover 검사가 툴팁 지연을 프레임 수로 기다린다

- 날짜: 2026-12-15
- 대상 검사: `application::domains::editor::unicode_links_tests::실제_app_보이지_않는_문자는_테두리로_강조하고_주석_안은_숨기며_disable_명령으로_끈다`
- 실패 기록: fix-desktop-8 sweep 수집 실행 7(8-thread, 저우선순위) `panicked at src/domains/../application-unicode-links-tests.rs:117:9: unicode hover 문구`
- 분류: 검사 결함(제품 동작 변화 없음). 앞 lane 원인 유형 (가)~(바)에 없는 새 유형으로 기록합니다: (사) egui 시간이 프레임 수로만 흐르는 helper로 시간 기반 지연(툴팁)을 벽시계 deadline 안에서 기다림
- 수정 기록: `docs/quality-assurance/2026-12-14-native-lane-fix-desktop-8-sweep.md` 4.5절
- 원인 확정 수준: 아래 원인은 느린 프레임 주입으로 같은 phase 메시지를 만든 가설입니다. 실패한 수집 실행 7에서 프레임 시간·egui 시간을 실측하지 않았으므로 그 실행의 실제 원인이 이것이었다고 확정하지 않습니다(같은 QA 11.1절).

## 원인

- 검사 helper `frame`(`application-unicode-links-tests.rs`)은 `egui::RawInput.time`을 비워 둡니다. 이때 egui 시간은 프레임마다 `predicted_dt`(1/60초)만큼만 흐릅니다(`native/vendor/egui-input/src/input_state/mod.rs` 374행).
- NBSP hover 문구는 편집기 본문 응답의 `on_hover_ui`로 그려지는 egui 툴팁이라, 포인터가 멈춘 뒤 egui 시간으로 `tooltip_delay`(0.5초)가 지나야 열립니다(`native/vendor/egui-input/src/containers/tooltip.rs` 354~376행). 곧 포인터 이동 뒤 30프레임 이상이 필요합니다.
- 검사는 그 문구를 `frame_until`(벽시계 10초 deadline, 프레임 사이 20ms sleep)로 기다립니다. 한 프레임이 약 0.33초를 넘으면(저우선순위·과부하) 10초 안에 30프레임을 못 그려 툴팁 지연이 끝나기 전에 deadline이 지납니다.
- 실제 앱(eframe)은 프레임마다 실제 경과 시간을 넣으므로 이 경합이 없습니다. 제품 결함이 아닙니다.

## 재현(결정적, 임시 검사, 지움)

원래 검사와 같은 fixture·hover 위치에서 포인터를 옮긴 뒤 프레임마다 400ms를 쉬며(느린 프레임 주입) 같은 10초 deadline으로 문구를 기다렸습니다.

- 고치기 전 순서: `panicked at src/domains/../application-unicode-links-tests.rs:231:9: DIAG unicode hover 문구 after 24 slow frames, egui time=0.6000000312924385`(`0 passed; 1 failed`). 24프레임 동안 egui 시간은 0.4초만 흘렀습니다.
- 고친 순서(아래 해결)에 같은 400ms 주입: `DIAG hover after 1 slow frames`, `2 passed; 0 failed`(임시 검사와 고친 실제 검사).

## 해결

포인터를 옮긴 프레임 뒤에 egui 시간을 `현재 + tooltip_delay + TOOLTIP_SETTLE_SECONDS(1초)`로 지정한 프레임 하나를 그립니다(`frame_at`, `RawInput.time` 지정). 툴팁 지연이 프레임 수와 무관하게 끝나므로 문구 대기는 툴팁이 실제로 그려졌는지만 봅니다. 같은 방식은 이미 `application-json-tests.rs` 1856~1875행과 `problems-tests.rs` 680·789행이 씁니다. deadline은 바꾸지 않았습니다.

## 같은 유형 후보

- `application-git-header-tests.rs` 269~277행 "switcher tooltip": `application-git-base-tests.rs`의 `frame`도 `time`을 비워 두고 `until`(20초, sleep 없음)로 툴팁을 기다립니다. 필요한 프레임 수가 적고(400ms 지연 = 24프레임) deadline이 길어 한 프레임이 0.8초를 넘어야 실패하므로 이번에는 후보로만 둡니다.
- 시간 지정은 툴팁 검사의 만능 해법이 아닙니다. 이미 툴팁 전에 egui 시간을 지정하는 JSON peek hover 검사(`application-json-tests.rs`)도 같은 수집 실행 7에서 한 번 실패했고 원인은 미확정입니다(같은 QA 4.7절). 다른 툴팁 검사가 실패하면 먼저 느린 프레임 주입으로 이 유형인지 재현한 뒤에만 이 해결을 씁니다.
