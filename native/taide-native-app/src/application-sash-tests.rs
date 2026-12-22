use super::*;
use taide_native_editor::symbol_locations::{Command, Kind, Mode};

const SASH_SIZE: f32 = 4.0;
const DIFF_SCREEN: egui::Vec2 = egui::vec2(2600.0, 1800.0);
const DIFF_MINIMUM_HEIGHT: f32 = 300.0;
const FRAMES_200_MS: usize = 12;
const FRAMES_500_MS: usize = 30;

fn button(pos: egui::Pos2, pressed: bool) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(pos),
        egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

fn filled(output: &egui::FullOutput, color: egui::Color32, rect: egui::Rect) -> bool {
    output.shapes.iter().any(|clipped| {
        matches!(&clipped.shape, egui::Shape::Rect(shape)
            if shape.fill == color
                && (shape.rect.min - rect.min).length() < 1.0
                && (shape.rect.max - rect.max).length() < 1.0)
    })
}

fn assert_hover_color(
    application: &mut NativeApplication,
    context: &egui::Context,
    screen: egui::Vec2,
    handle: egui::Pos2,
    (all, sashes): (&[egui::Rect], &[egui::Rect]),
) {
    let color = application.editor_state.find_appearance.focus;
    let mut frames = |events, count| {
        let mut output = step_sized(application, context, screen, events);
        for _ in 0..count {
            output = step_sized(application, context, screen, Vec::new());
        }
        output
    };
    let entered = frames(vec![egui::Event::PointerMoved(handle)], FRAMES_200_MS);
    let rested = frames(Vec::new(), FRAMES_500_MS);
    for sash in all {
        assert!(!filled(&entered, color, *sash), "early color at {sash:?}");
        assert_eq!(
            filled(&rested, color, *sash),
            sashes.contains(sash),
            "{sash:?} with the pointer at {handle:?}"
        );
    }
}

fn shown(context: &egui::Context, id: egui::Id) -> egui::Rect {
    context
        .read_response(id)
        .unwrap_or_else(|| panic!("{id:?} was not shown"))
        .rect
}

#[test]
fn 실제_app의_참조_peek과_hover와_완성_목록의_sash는_300ms_머문_뒤_테마_focus_border로_물들고_hover_모서리는_두_축을_함께_줄인다()
 {
    let (mut panes, view, left_body) = scss_editor_ready("sash");
    let context = panes.context.clone();
    let application = panes.fixture.application.as_mut().unwrap();
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    let push = |application: &mut NativeApplication, edit| {
        application
            .editor_state
            .document_edits
            .push((panes.ids.left.clone(), edit));
    };
    push(
        application,
        DocumentEdit::Location(Command::Request {
            kind: Kind::References,
            mode: Mode::Peek,
        }),
    );
    step_until(application, &context, "peek", |_, _| {
        context
            .read_response(body.with("location-height"))
            .is_some()
    });
    step(application, &context, Vec::new());
    let peek = ["location-sash", "location-height"].map(|name| shown(&context, body.with(name)));
    for sash in peek {
        assert_hover_color(
            application,
            &context,
            SCREEN,
            sash.center(),
            (&peek, &[sash]),
        );
    }
    push(application, DocumentEdit::Location(Command::Close));
    step_until(application, &context, "peek closed", |application, _| {
        application
            .editor_state
            .editor_locations
            .current(view)
            .is_none()
    });

    let property = SCSS_SOURCE.find(SCSS_PROPERTY).unwrap() + 1;
    focus_scss_usage(application, &context, view, property);
    push(
        application,
        DocumentEdit::Documentation(taide_native_editor::documentation::Command::ShowHover),
    );
    let widget = body.with("documentation-hover");
    let edge = |width: bool, height: bool| widget.with(("resize", width, height));
    step_until(application, &context, "hover", |_, _| {
        context.read_response(edge(true, true)).is_some()
    });
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    let hover = [
        shown(&context, edge(true, false)),
        shown(&context, edge(false, true)),
    ];
    let corner = shown(&context, edge(true, true)).center();
    assert_hover_color(application, &context, SCREEN, corner, (&hover, &hover));
    let is_above = corner.y < hover[0].center().y;
    let inward = left_body.width() / 8.0;
    let end = corner + egui::vec2(-inward, if is_above { inward } else { -inward });
    step(application, &context, button(corner, true));
    let dragged = step(application, &context, vec![egui::Event::PointerMoved(end)]);
    assert_eq!(
        dragged.platform_output.cursor_icon,
        egui::CursorIcon::AllScroll
    );
    step(application, &context, button(end, false));
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    let resized = [
        shown(&context, edge(true, false)),
        shown(&context, edge(false, true)),
    ];
    assert!(
        (hover[1].width() - resized[1].width() - inward).abs() < 1.0,
        "{hover:?} -> {resized:?}"
    );
    assert!(
        resized[0].height() < hover[0].height() - 1.0,
        "{hover:?} -> {resized:?}"
    );
    push(
        application,
        DocumentEdit::Documentation(taide_native_editor::documentation::Command::HideHover),
    );
    step_until(application, &context, "hover closed", |application, _| {
        !scss_hover_open(application, view)
    });
    step(application, &context, vec![egui::Event::PointerGone]);
    push(
        application,
        DocumentEdit::Documentation(taide_native_editor::documentation::Command::ShowHover),
    );
    step_until(application, &context, "hover reopened", |application, _| {
        scss_hover_open(application, view)
    });
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    let reopened = [
        shown(&context, edge(true, false)),
        shown(&context, edge(false, true)),
    ];
    for (before, after) in hover.iter().zip(&reopened) {
        assert!(
            (before.min - after.min).length() < 1.0 && (before.max - after.max).length() < 1.0,
            "{hover:?} -> {reopened:?}"
        );
    }
    push(
        application,
        DocumentEdit::Documentation(taide_native_editor::documentation::Command::HideHover),
    );
    step_until(application, &context, "hover closed", |application, _| {
        !scss_hover_open(application, view)
    });

    focus_scss_usage(
        application,
        &context,
        view,
        SCSS_SOURCE.find(SCSS_PROPERTY).unwrap() + SCSS_PROPERTY_PREFIX.len(),
    );
    push(
        application,
        DocumentEdit::Completion(taide_native_editor::completion::Command::Trigger),
    );
    let widget = body.with("completion-list");
    let edge = |width: bool, height: bool| widget.with(("resize", width, height));
    step_until(application, &context, "completion list", |_, _| {
        context.read_response(edge(true, true)).is_some()
    });
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    let list = [
        shown(&context, edge(true, false)),
        shown(&context, edge(false, true)),
    ];
    let corner = shown(&context, edge(true, true)).center();
    assert_hover_color(application, &context, SCREEN, corner, (&list, &list));
    assert_eq!(scss_text(application, view), SCSS_SOURCE);
}

#[test]
fn 실제_app의_diff_탭_가운데_분할선은_300ms_머문_뒤와_끄는_동안에만_테마_focus_border로_물든다() {
    let Panes {
        mut fixture,
        context,
        ids: _panes,
    } = panes_at(
        "diff-sash",
        |root| TabKind::Diff {
            path: diff_repository(root, &[DIFF_COMMITTED], DIFF_EDITED),
            staged: false,
            compare_with: None,
            rev: None,
            parent_rev: None,
            before_path: None,
        },
        |_| {},
    );
    let application = fixture.application.as_mut().unwrap();
    step_until(application, &context, "diff", |_, output| {
        has_text(output, DIFF_CHANGED) && has_text(output, DIFF_REMOVED)
    });
    for _ in 0..SETTLE_FRAMES {
        step_sized(application, &context, DIFF_SCREEN, Vec::new());
    }
    let border = application
        .git_state
        .diff_appearance
        .expect("diff appearance")
        .colors
        .border;
    let split = |output: &egui::FullOutput| {
        let line = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(shape)
                    if shape.fill == border
                        && shape.rect.width() == 1.0
                        && shape.rect.height() > DIFF_MINIMUM_HEIGHT =>
                {
                    Some(shape.rect)
                }
                _ => None,
            })
            .expect("the side by side border");
        egui::Rect::from_x_y_ranges(
            line.left() - SASH_SIZE / 2.0..=line.left() + SASH_SIZE / 2.0,
            line.y_range(),
        )
    };
    let output = step_sized(application, &context, DIFF_SCREEN, Vec::new());
    let sash = split(&output);
    let start = sash.center();
    assert_hover_color(
        application,
        &context,
        DIFF_SCREEN,
        start,
        (&[sash], &[sash]),
    );

    let color = application.editor_state.find_appearance.focus;
    let end = start - egui::vec2(sash.height() / 8.0, 0.0);
    step_sized(application, &context, DIFF_SCREEN, button(start, true));
    let mut frames = |events, count| {
        let mut output = step_sized(application, &context, DIFF_SCREEN, events);
        for _ in 0..count {
            output = step_sized(application, &context, DIFF_SCREEN, Vec::new());
        }
        output
    };
    let dragged = frames(vec![egui::Event::PointerMoved(end)], FRAMES_200_MS);
    let moved = split(&dragged);
    assert!((moved.center().x - end.x).abs() <= 1.0, "{moved:?} {end:?}");
    assert!(filled(&dragged, color, moved));
    let away = moved.center() - egui::vec2(sash.height() / 8.0, 0.0);
    frames(button(end, false), 0);
    let left = frames(vec![egui::Event::PointerMoved(away)], FRAMES_200_MS);
    assert_eq!(split(&left), moved);
    assert!(!filled(&left, color, moved));
}
