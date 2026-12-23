use super::*;
use crate::application::inlay_hints_tests::{body_view, fixture_with_language, key, paint};
use taide_native_editor::view::{Selection, SelectionSet};

const TEXT: &str = "alpha beta\ngamma delta\n";
const MOVED: &str = "alpha \ngamma betadelta\n";
const COPIED: &str = "alpha beta\ngamma betadelta\n";
const BETA: &str = "beta";
const DELTA: &str = "delta";
const FRAME_SIZE: egui::Vec2 = egui::vec2(1000.0, 700.0);
const CHARACTER_INSET: f32 = 1.0;
const GEOMETRY_FRAMES: usize = 16;
const DOUBLE_CLICK_FRAMES: usize = 30;
const FIND_POINTER_INSET: f32 = 60.0;
const FIND_CENTER: f32 = 20.0;
const MARKER_WIDTH: f32 = 2.0;
const MARKER_COLORS: [egui::Color32; 2] = [
    egui::Color32::BLACK,
    egui::Color32::from_rgb(0xAE, 0xAF, 0xAD),
];
const MESSAGE: &str = "No definition found for 'delta'";
const LINE_NUMBER_INSET: f32 = 4.0;

pub(super) fn frame(
    application: &mut NativeApplication,
    context: &egui::Context,
    events: Vec<egui::Event>,
    modifiers: egui::Modifiers,
) -> egui::FullOutput {
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, FRAME_SIZE)),
            events: std::iter::once(egui::Event::ModifiersChanged(modifiers))
                .chain(events)
                .collect(),
            ..Default::default()
        },
        |ui| eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest()),
    );
    output.textures_delta.clear();
    output
}

pub(super) fn point(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
    byte: usize,
) -> egui::Pos2 {
    for _ in 0..GEOMETRY_FRAMES {
        if let Some(caret) = application
            .editor_state
            .surface
            .links
            .geometry(view)
            .and_then(|geometry| geometry.caret_rect(byte))
        {
            return egui::pos2(caret.left() + CHARACTER_INSET, caret.center().y);
        }
        paint(application, context, Vec::new());
    }
    panic!("caret {byte} was not laid out");
}

fn select(application: &mut NativeApplication, view: ViewId, anchor: usize, head: usize) {
    let current = application.store.views().get(view).unwrap().clone();
    application
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection { anchor, head }],
            },
            current.scroll,
            current.folds,
        )
        .unwrap();
}

fn text(application: &NativeApplication, view: ViewId) -> String {
    let document = application.store.views().get(view).unwrap().document;
    application
        .store
        .documents()
        .snapshot(document)
        .unwrap()
        .rope
        .to_string()
}

fn selections(application: &NativeApplication, view: ViewId) -> Vec<(usize, usize)> {
    application
        .store
        .views()
        .get(view)
        .unwrap()
        .selection
        .selections
        .iter()
        .map(|selection| (selection.anchor, selection.head))
        .collect()
}

fn button(position: egui::Pos2, pressed: bool, modifiers: egui::Modifiers) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(position),
        egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers,
        },
    ]
}

fn drag(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
    drop: egui::Pos2,
    modifiers: egui::Modifiers,
) -> egui::FullOutput {
    drag_from(application, context, view, BETA, drop, modifiers)
}

fn drag_from(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
    word: &str,
    drop: egui::Pos2,
    modifiers: egui::Modifiers,
) -> egui::FullOutput {
    let start = TEXT.find(word).unwrap();
    let press = point(application, context, view, start + 1);
    let near = point(application, context, view, start + 2);
    frame(
        application,
        context,
        button(press, true, egui::Modifiers::NONE),
        egui::Modifiers::NONE,
    );
    frame(
        application,
        context,
        vec![egui::Event::PointerMoved(near)],
        modifiers,
    );
    let dragging = frame(
        application,
        context,
        vec![egui::Event::PointerMoved(drop)],
        modifiers,
    );
    assert_eq!(text(application, view), TEXT);
    frame(
        application,
        context,
        button(drop, false, modifiers),
        modifiers,
    );
    frame(application, context, Vec::new(), egui::Modifiers::NONE);
    dragging
}

#[test]
fn 실제_app의_선택_텍스트를_끌어_놓으면_옮기고_트리거_수정키는_복사하며_각각_한_번에_되돌린다() {
    let mut fixture = fixture_with_language(TEXT, "txt");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let start = TEXT.find(BETA).unwrap();
    let target = TEXT.find(DELTA).unwrap();
    let command = egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND;
    let trigger = if context.os().is_mac() {
        egui::Modifiers::ALT
    } else {
        egui::Modifiers::CTRL
    };
    select(application, view, start, start + BETA.len());
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    paint(application, &context, Vec::new());

    let drop = point(application, &context, view, target);
    let dragging = drag(application, &context, view, drop, egui::Modifiers::NONE);
    assert_eq!(
        dragging.platform_output.cursor_icon,
        egui::CursorIcon::Default
    );
    assert_eq!(text(application, view), MOVED);
    let moved_start = target - BETA.len();
    assert_eq!(selections(application, view), vec![(moved_start, target)]);
    paint(application, &context, key(egui::Key::Z, command));
    assert_eq!(text(application, view), TEXT);
    assert_eq!(
        selections(application, view),
        vec![(start, start + BETA.len())]
    );
    for _ in 0..DOUBLE_CLICK_FRAMES {
        paint(application, &context, Vec::new());
    }

    let drop = point(application, &context, view, target);
    let dragging = drag(application, &context, view, drop, trigger);
    assert_eq!(dragging.platform_output.cursor_icon, egui::CursorIcon::Copy);
    assert_eq!(text(application, view), COPIED);
    assert_eq!(
        selections(application, view),
        vec![(target, target + BETA.len())]
    );
    paint(application, &context, key(egui::Key::Z, command));
    assert_eq!(text(application, view), TEXT);
    assert!(
        !application
            .failure_log
            .logged
            .iter()
            .any(|message| message.contains("native editor failed"))
    );
}

fn has_drop_marker(output: &egui::FullOutput) -> bool {
    output.shapes.iter().any(|clipped| match &clipped.shape {
        egui::Shape::Rect(rect) => {
            rect.rect.width() == MARKER_WIDTH && MARKER_COLORS.contains(&rect.fill)
        }
        _ => false,
    })
}

#[test]
fn 실제_app의_찾기_위젯_위로_끌면_표식을_옮기지_않고_편집기를_덮은_창이라_놓아도_본문을_바꾸지_않는다()
 {
    let mut fixture = fixture_with_language(TEXT, "txt");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let start = TEXT.find(BETA).unwrap();
    let command = egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND;
    select(application, view, start, start + BETA.len());
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    point(application, &context, view, start);
    let closed = application
        .editor_state
        .surface
        .links
        .geometry(view)
        .unwrap()
        .rect;
    paint(application, &context, key(egui::Key::F, command));
    for _ in 0..GEOMETRY_FRAMES {
        paint(application, &context, Vec::new());
    }
    assert!(
        application
            .editor_state
            .editor_find
            .get(&view)
            .is_some_and(|find| find.visible)
    );
    let open = application
        .editor_state
        .surface
        .links
        .geometry(view)
        .unwrap();
    assert_eq!(open.rect, closed);
    let minimap = open.minimap_rect.map_or(0.0, |rect| rect.width());
    let over_find = open.rect.right_top() + egui::vec2(-minimap - FIND_POINTER_INSET, FIND_CENTER);
    let outside = point(application, &context, view, TEXT.find(DELTA).unwrap());
    let dragging = drag(application, &context, view, outside, egui::Modifiers::NONE);
    assert!(has_drop_marker(&dragging));
    paint(application, &context, key(egui::Key::Z, command));
    assert_eq!(text(application, view), TEXT);
    select(application, view, start, start + BETA.len());
    for _ in 0..DOUBLE_CLICK_FRAMES {
        paint(application, &context, Vec::new());
    }
    let dragging = drag(
        application,
        &context,
        view,
        over_find,
        egui::Modifiers::NONE,
    );
    assert!(!has_drop_marker(&dragging));
    assert_eq!(text(application, view), TEXT);
    assert_eq!(
        selections(application, view),
        vec![(start, start + BETA.len())]
    );
}

#[test]
fn 실제_app의_말풍선_위로_끌면_표식을_옮기지_않고_놓아도_본문을_바꾸지_않는다() {
    let mut fixture = fixture_with_language(TEXT, "txt");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let start = TEXT.find(DELTA).unwrap();
    select(application, view, start, start + DELTA.len());
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    point(application, &context, view, start);
    application
        .editor_state
        .surface
        .message
        .open(&mut application.store, view, MESSAGE.into())
        .unwrap();
    for _ in 0..GEOMETRY_FRAMES {
        paint(application, &context, Vec::new());
    }
    let painted = application
        .editor_state
        .surface
        .message
        .painted(view)
        .unwrap();
    assert!(painted.above);
    let over_message = painted.node.center();
    let dragging = drag_from(
        application,
        &context,
        view,
        DELTA,
        over_message,
        egui::Modifiers::NONE,
    );
    assert_eq!(
        application.editor_state.surface.message.visible_text(view),
        Some(MESSAGE)
    );
    assert!(!has_drop_marker(&dragging));
    assert_eq!(text(application, view), TEXT);
    assert_eq!(
        selections(application, view),
        vec![(start, start + DELTA.len())]
    );
}

fn hover_cursor(
    application: &mut NativeApplication,
    context: &egui::Context,
    position: egui::Pos2,
) -> egui::CursorIcon {
    frame(
        application,
        context,
        vec![egui::Event::PointerMoved(position)],
        egui::Modifiers::NONE,
    );
    frame(application, context, Vec::new(), egui::Modifiers::NONE)
        .platform_output
        .cursor_icon
}

#[test]
fn 실제_app의_파일_편집기_글자_위는_i자이고_줄_번호와_말풍선_위는_화살표다() {
    let mut fixture = fixture_with_language(TEXT, "txt");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let start = TEXT.find(DELTA).unwrap();
    let on_text = point(application, &context, view, start + 1);
    let gutter = application
        .editor_state
        .surface
        .links
        .geometry(view)
        .unwrap()
        .gutter_rect;
    let on_line_number = egui::pos2(gutter.left() + LINE_NUMBER_INSET, on_text.y);
    assert_eq!(
        hover_cursor(application, &context, on_text),
        egui::CursorIcon::Text
    );
    assert_eq!(
        hover_cursor(application, &context, on_line_number),
        egui::CursorIcon::Default
    );

    application
        .editor_state
        .surface
        .message
        .open(&mut application.store, view, MESSAGE.into())
        .unwrap();
    for _ in 0..GEOMETRY_FRAMES {
        paint(application, &context, Vec::new());
    }
    let over_message = application
        .editor_state
        .surface
        .message
        .painted(view)
        .unwrap()
        .node
        .center();
    assert_eq!(
        hover_cursor(application, &context, over_message),
        egui::CursorIcon::Default
    );
    assert_eq!(
        application.editor_state.surface.message.visible_text(view),
        Some(MESSAGE)
    );
}
