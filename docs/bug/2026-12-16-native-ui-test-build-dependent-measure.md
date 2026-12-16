# UI 검사: button_audit 가 잘려 보이는 글의 전체 rect 를 재서 fallback 가운데 단언이 backtrace 길이(빌드 설정)에 따라 갈림

> 작성일: 2026-12-16 · lane `fix-desktop-18` fallback-stack 묶음(ci18-fallback-stack, ci18-build-dependent-tests) · QA `docs/quality-assurance/2026-12-16-native-lane-fix-desktop-18-fallback-stack.md` · 함께 고친 제품 결함 `docs/bug/2026-12-16-native-error-boundary-stack.md`

## 대상 파일

- `native/taide-native-ui/src/button-audit.rs` `collect`·`content_block`, 새 `nodes`
- `native/taide-native-ui/src/error-boundary-tests.rs` `개발_빌드의_stack이_넘치면_원본_pre_overflow_auto처럼_오른쪽_10px_둥근_세로_막대를_그린다`
- 영향받은 검사: `native/taide-native-ui/tests/workbench.rs` `assert_fallback`을 지나는 fallback 검사(이 lane 에서 바꾸지 않음)

## 증상

2026-12-16 00:05 CI(run 49565374049, 커밋 13141dd0)의 native job 이 UI crate `--test workbench` 4건으로 실패했습니다: `welcome_fallback은_프로젝트가_생겨_사라졌다가_다시_0개가_되면_새_welcome으로_그린다`, `welcome_panic은_welcome만_fallback으로_바꾸고_상태표시줄을_유지하며_재시도로_새로_그린다`, `루트_fallback은_진행_중인_탭과_프로젝트_drag를_버려_재시도_뒤에_떨구지_않는다`, `루트_panic은_창_전체를_fallback으로_바꾸고_그_pass_intent를_버리며_재시도는_창을_다시_적재한다`. 모두 `tests/workbench.rs` 7268행 `assert_fallback`에서 `content [[-758.8 296.5] - [2028.8 1189.0]] is [-5.0 340.2] off the center of [[0.0 29.0] - [1280.0 776.0]]` 같은 메시지였습니다(로그 `/Users/hyunseokbyun/development/TAIDE-lanes/logs/ci-artifacts-1214/run-49565374049/ui.log` 1561-1611행). 같은 커밋의 로컬 게이트(gate-1215d, debug 정보 있음)는 UI 1176 건 모두 통과했습니다.

## 재현

메인이 13141dd0 코드에서 `env CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 cargo test … --test workbench -- welcome_fallback welcome_panic 루트_fallback 루트_panic`으로 CI 와 같은 값의 `0 passed; 4 failed; 96 filtered out`을 얻었고, debug 정보가 있는 평소 설정에서는 같은 코드가 통과했습니다. 실패는 부하나 시점이 아니라 빌드 설정으로 결정됩니다.

## 원인

- `button_audit::collect`는 clip rect 와 겹치는 글·아이콘 도형을 고른 뒤 도형의 잘리지 않은 전체 rect 를 내용으로 썼습니다(27328e5e `button-audit.rs` 159행 `content.extend(item.filter(|item| clip.intersects(item.rect)))`).
- `content_block`은 rect 의 가운데가 영역 안인 것만 합칩니다. scroll 상자 안에서 잘려 보이는 stack 글 전체(위 실패에서 폭 2787.6, 높이 892.5)가 내용으로 잡히는지가 그 글의 가운데 위치, 곧 backtrace 의 줄 수에 달렸습니다.
- backtrace 길이는 빌드 설정에 따라 다릅니다(`error-boundary.rs` `stack`: `Backtrace::force_capture()`). CI 는 `CARGO_PROFILE_DEV_DEBUG=0`이라 frame 마다 파일·줄 번호 줄이 없어 글이 짧고(세로 296.5 ~ 1189.0, 가운데 742.8 < 영역 아래 776) 내용에 잡혀 가운데 단언이 깨졌습니다. 로컬 debug 설정은 줄이 더 많아 글 가운데가 영역 밖이라 걸러져 우연히 통과했습니다(로컬 값은 메인 진단, 이 lane 이 옛 코드로 다시 재지 않음).
- 같은 부류: `개발_빌드의_stack이_넘치면_…`(lib)은 실제 panic 의 backtrace 가 400×128 보다 크다는 전제에서만 "막대가 영역 오른쪽 끝" 단언이 맞습니다. 지금 두 설정 모두 그 전제가 맞아 통과하지만 결과가 backtrace 길이에 달려 있습니다.

## 해결

- `collect`는 도형의 보이는 부분(`rect ∩ clip`)을 내용으로 쓰고, 보이는 부분이 없으면 버립니다. 버튼 소속(가장 작은 버튼이 보이는 부분의 가운데를 포함)도 보이는 부분으로 정합니다.
- `content_block`은 egui 기본 막대의 접근성 노드(`Role::ScrollBar`, 벤더 `scroll_area.rs` 1338-1340 `WidgetType::ScrollBar`)도 합칩니다. 원본 `overflow-auto` 상자의 막대는 상자 안 자리를 차지하고 상자째 `items-center`로 가운데에 놓이는데, 보이는 글만 재면 막대 칸(10px)이 빠져 가운데가 5px 어긋나기 때문입니다. 버튼 노드와 막대 노드는 공용 `nodes(output, role)`로 읽습니다.
- `개발_빌드의_stack이_넘치면_…`은 실제 backtrace 대신 영역보다 넓고 128px 보다 높은 정해진 stack 을 넣고(`fallback_with_stack`), 그 전제를 단언으로 확인한 뒤 기존 단언(세로 thumb 폭 10, 오른쪽 끝 = 영역 오른쪽, 위 = 설명 아래 + 8, 모서리 5)을 그대로 둡니다. 실제 panic → stack 표시 경로는 workbench 의 `cfg!(debug_assertions)` 단언(`panicked at ` + 메시지, 7396-7404·7734-7742행)과 `reset_viewport는_…`(렌더 → 주입 → fallback 단언)이 계속 덮습니다.

## 검사

- `button_audit::tests::스크롤_영역이_자른_글은_보이는_부분만_재고_스크롤_막대는_내용_묶음에_든다`: 200×120 scroll 상자 안의 20줄×80열 글과 두 막대의 묶음이 상자와 같음. 리뷰 반영에서 입력이 옛 측정과 새 측정을 가르는지도 단언합니다(잘리지 않은 글 전체가 상자보다 두 축 모두 큼, 보이는 글만으로는 오른쪽·아래가 막대 폭만큼 모자람, QA 10절).
- `error_boundary::tests::개발_빌드의_stack_줄_수와_줄_길이가_달라도_…`(리뷰 반영): 정해진 stack 16가지 크기(줄 1·6·20·80 × 열 4·40·80·400)에서 상자가 영역 폭·128px 안이고 fallback 묶음 가운데·버튼 단언이 통과하며, 그 크기들에 "영역보다 넓은데 글 전체의 가운데가 영역 안"인 경우와 "글 전체의 가운데가 영역 밖"인 경우가 모두 있음을 단언합니다(옛 측정이 넣고 빼던 두 갈래, QA 10절).
- workbench fallback 검사 4건이 CI 설정에서 통과, UI crate 전체가 두 설정에서 같은 수로 통과(QA 5절, 10절).

## 남은 위험

- 보이는 부분만 재므로, 자기 clip 밖으로 넘친 내용(이번 제품 결함처럼 scroll viewport 밖으로 나간 글)은 이 측정으로 더는 드러나지 않습니다. 그런 결함은 해당 화면의 전용 검사(이번에는 "첫 글자가 상자 왼쪽에서 시작" 단언)로 잡아야 합니다(QA 7절).
