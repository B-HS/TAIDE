use std::collections::HashSet;
use std::time::Instant;

use taide_model::ids::TabId;
use taide_native_ui::diff_view::Hunk;

use super::{RECOMPUTE_DELAY, State};

const HUNK: Hunk = Hunk {
    old_start: 1,
    old_lines: 1,
    new_start: 1,
    new_lines: 1,
};

#[test]
fn 첫_줄_diff는_바로_이후_변경은_200ms_뒤에_한_번만_계산한다() {
    let mut state = State::default();
    let tab = TabId::new();
    let now = Instant::now();
    state.insert("r".into(), "text".into());
    state.shown("r", tab.clone(), (1, 1), now);
    assert_eq!(state.due(now), vec![(tab.clone(), (1, 1))]);
    state.shown("r", tab.clone(), (1, 1), now);
    assert!(
        state.due(now).is_empty(),
        "진행 중인 같은 revision 은 다시 내지 않음"
    );
    state.finish(&tab, (1, 1), Ok((vec![HUNK], Vec::new())), Some((1, 1)));
    assert_eq!(state.hunks(&tab), [HUNK]);

    state.shown("r", tab.clone(), (1, 2), now);
    state.shown("r", tab.clone(), (1, 3), now + RECOMPUTE_DELAY / 2);
    assert!(
        state.due(now + RECOMPUTE_DELAY).is_empty(),
        "마지막 변경부터 다시 200ms"
    );
    assert_eq!(
        state.next_due(now + RECOMPUTE_DELAY),
        Some(RECOMPUTE_DELAY / 2)
    );
    assert_eq!(
        state.due(now + RECOMPUTE_DELAY + RECOMPUTE_DELAY / 2),
        vec![(tab.clone(), (1, 3))]
    );
    state.finish(&tab, (1, 3), Ok((Vec::new(), Vec::new())), Some((1, 4)));
    assert_eq!(
        state.hunks(&tab),
        [HUNK],
        "현재 revision 과 다른 응답은 버림"
    );
}

#[test]
fn 그려진_요청이_어느_창에도_없으면_대기_목록에서_지운다() {
    let mut state = State::default();
    let (shown, hidden) = (TabId::new(), TabId::new());
    state.insert("shown".into(), "a".into());
    state.insert("waiting".into(), "b".into());
    state.shown("shown", shown.clone(), (1, 1), Instant::now());
    state.retain(&HashSet::new(), &HashSet::from([shown.clone()]));
    assert_eq!(
        state.contents("shown"),
        "a",
        "다른 창으로 옮겨도 탭이 있으면 유지"
    );
    state.retain(&HashSet::from([shown.clone()]), &HashSet::new());
    assert_eq!(state.contents("shown"), "");
    assert_eq!(state.contents("waiting"), "b", "탭이 열리기 전 요청은 유지");
    state.retain(&HashSet::from([hidden]), &HashSet::new());
    assert!(state.hunks(&shown).is_empty());
    assert!(state.begin_resolve("waiting"));
    assert!(!state.begin_resolve("waiting"), "진행 중이면 무시");
    state.finish_resolve("waiting");
    assert!(!state.is_resolving("waiting"));
}

#[test]
fn hunk가_지금_revision으로_계산된_뒤에만_revert를_적용한다() {
    let mut state = State::default();
    let tab = TabId::new();
    let now = Instant::now();
    state.insert("r".into(), "text".into());
    state.shown("r", tab.clone(), (1, 1), now);
    assert!(!state.is_current(&tab, (1, 1)), "계산 전");
    state.due(now);
    state.finish(&tab, (1, 1), Ok((vec![HUNK], Vec::new())), Some((1, 1)));
    assert!(state.is_current(&tab, (1, 1)));
    state.shown("r", tab.clone(), (1, 2), now);
    assert!(
        !state.is_current(&tab, (1, 2)),
        "편집 뒤 다시 계산하기 전은 diff 가 낡음"
    );
    state.due(now + RECOMPUTE_DELAY);
    state.finish(
        &tab,
        (1, 2),
        Err(taide_model::error::AppError::Internal("stopped".into())),
        Some((1, 2)),
    );
    assert!(
        !state.is_current(&tab, (1, 2)),
        "실패한 계산은 이전 hunk 를 남기므로 적용하지 않음"
    );
}

const BAR_TEST_WIDTH: f32 = 640.0;
const BAR_BUTTONS: usize = 2;
const BAR_SETTLE_FRAMES: usize = 2;

#[test]
fn claude_diff_막대의_거절_수락_버튼은_원본_items_center_justify_center처럼_글자가_상자_가운데이고_나란한_버튼은_가운데와_높이가_같다()
 {
    use eframe::egui::{self, Color32, Pos2, Rect};

    let rect = Rect::from_min_size(Pos2::ZERO, egui::vec2(BAR_TEST_WIDTH, super::BAR_HEIGHT));
    let appearance = super::Appearance {
        background: Color32::BLACK,
        border: Color32::GRAY,
        foreground: Color32::WHITE,
    };
    let mut failures = Vec::new();
    for is_resolving in [false, true] {
        let context = egui::Context::default();
        context.enable_accesskit();
        let mut output = None;
        for _ in 0..BAR_SETTLE_FRAMES {
            let mut frame = context.run_ui(
                egui::RawInput {
                    screen_rect: Some(rect),
                    ..Default::default()
                },
                |ui| {
                    super::bar(ui, rect, appearance, ["Reject", "Accept"], is_resolving);
                },
            );
            frame.textures_delta.clear();
            output = Some(frame);
        }
        let output = output.expect("a rendered frame");
        let buttons = taide_native_ui::button_audit::buttons(&output, rect);
        let measured = buttons
            .iter()
            .filter(|button| button.block().is_some())
            .count();
        if measured != BAR_BUTTONS {
            failures.push(format!("resolving {is_resolving}: {buttons:#?}"));
        }
        failures.extend(
            taide_native_ui::button_audit::findings(&buttons, |_| true)
                .into_iter()
                .map(|finding| format!("resolving {is_resolving}: {finding}")),
        );
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
