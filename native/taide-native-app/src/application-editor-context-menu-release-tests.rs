use eframe::egui;
use taide_native_editor::view::{Selection, ViewId};
use taide_native_ui::editor_geometry::EditorGeometry;

use crate::application::NativeApplication;
use crate::application::inlay_hints_tests::{
    body_view, fixture_with_language, key, paint, text_contains, wait,
};

const TEXT: &str = "delta beta\ngamma delta";
const CHANGE_ALL: &str = "Change All Occurrences";
const CHANGE_ALL_COMMAND: &str = "editor.action.changeAll";
const INVOCATION_TRACE: &str = "native-editor-context-menu-invocation";
const GEOMETRY_FRAMES: usize = 16;
const KEPT_OPEN_FRAMES: usize = 8;
const LINES_BELOW_TEXT: f32 = 3.0;
const SUBPIXEL_OFFSETS: [f32; 5] = [0.0, 0.2, 0.4, 0.6, 0.8];

fn geometry(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
) -> EditorGeometry {
    for _ in 0..GEOMETRY_FRAMES {
        paint(application, context, Vec::new());
        if let Some(geometry) = application.editor_state.surface.links.geometry(view) {
            return geometry.clone();
        }
    }
    panic!("편집기를 배치하지 않았습니다");
}

fn secondary(position: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: position,
        button: egui::PointerButton::Secondary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

fn text_center(output: &egui::FullOutput, label: &str) -> Option<egui::Pos2> {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == label => {
                Some(egui::Rect::from_min_size(text.pos, text.galley.size()).center())
            }
            _ => None,
        })
}

fn selections(application: &NativeApplication, view: ViewId) -> Vec<Selection> {
    application
        .store
        .views()
        .get(view)
        .unwrap()
        .selection
        .selections
        .clone()
}

#[test]
fn 실제_app_편집기_빈_부분의_제자리_우클릭은_메뉴를_열어_두고_고른_항목을_실행한다() {
    let mut fixture = fixture_with_language(TEXT, "txt");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    let geometry = geometry(application, &context, view);
    let end = geometry.caret_rect(TEXT.len()).unwrap();
    let empty = egui::pos2(
        geometry.content_rect.center().x,
        end.bottom() + geometry.line_height * LINES_BELOW_TEXT,
    );
    assert!(geometry.content_rect.contains(empty));
    let mut closed = Vec::new();
    for is_same_frame in [false, true] {
        for offset in SUBPIXEL_OFFSETS {
            let case = format!("offset {offset}, release in the same frame: {is_same_frame}");
            let position = empty + egui::vec2(offset, offset);
            let mut events = vec![
                egui::Event::PointerMoved(position),
                secondary(position, true),
            ];
            if is_same_frame {
                events.push(secondary(position, false));
            } else {
                paint(application, &context, events);
                events = vec![secondary(position, false)];
            }
            let released = paint(application, &context, events);
            assert!(
                text_contains(&released, CHANGE_ALL),
                "{case}: the menu did not open"
            );
            let mut kept_frames = 0;
            while kept_frames < KEPT_OPEN_FRAMES
                && text_contains(&paint(application, &context, Vec::new()), CHANGE_ALL)
            {
                kept_frames += 1;
            }
            if kept_frames < KEPT_OPEN_FRAMES {
                closed.push(format!("{case}: open {kept_frames} frames"));
            }
            assert_eq!(
                selections(application, view),
                [Selection {
                    anchor: TEXT.len(),
                    head: TEXT.len()
                }],
                "{case}"
            );
            paint(
                application,
                &context,
                key(egui::Key::Escape, egui::Modifiers::NONE),
            );
            assert!(
                !text_contains(&paint(application, &context, Vec::new()), CHANGE_ALL),
                "{case}: escape kept the menu"
            );
        }
    }
    assert!(
        closed.is_empty(),
        "the release of the opening right click closed the editor menu:\n{}",
        closed.join("\n")
    );
    paint(
        application,
        &context,
        vec![egui::Event::PointerMoved(empty), secondary(empty, true)],
    );
    paint(application, &context, vec![secondary(empty, false)]);
    let shown = paint(application, &context, Vec::new());
    let item = text_center(&shown, CHANGE_ALL).expect("the menu closed before the click");
    paint(
        application,
        &context,
        vec![
            egui::Event::PointerMoved(item),
            egui::Event::PointerButton {
                pos: item,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: egui::Modifiers::NONE,
            },
            egui::Event::PointerButton {
                pos: item,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: egui::Modifiers::NONE,
            },
        ],
    );
    let second = TEXT.rfind("delta").unwrap();
    wait(application, &context, "change all", |application| {
        selections(application, view).len() == TEXT.matches("delta").count()
    });
    let trace =
        context.data(|data| data.get_temp::<(String, bool, bool)>(egui::Id::new(INVOCATION_TRACE)));
    assert_eq!(trace, Some((CHANGE_ALL_COMMAND.to_owned(), true, true)));
    assert!(
        selections(application, view)
            .iter()
            .any(|selection| selection.anchor.min(selection.head) == second)
    );
    assert!(!text_contains(
        &paint(application, &context, Vec::new()),
        CHANGE_ALL
    ));
}
