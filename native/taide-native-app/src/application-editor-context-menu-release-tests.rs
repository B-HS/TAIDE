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
const STICKY_HEADER: &str = "outer";
const STICKY_BODY_LINE: &str = "    body";
const STICKY_BODY_LINES: usize = 80;
const STICKY_SCROLLED_LINES: usize = 10;
const STICKY_CARET_LINE: usize = 20;
const FIRST_STICKY_ROW: usize = 0;
const STICKY_TOGGLE_KEY: &str = "settings.editorStickyScroll";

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

#[test]
fn 실제_app_고정_줄_우클릭은_누를_때_고정_줄_메뉴만_열고_편집기_메뉴와_선택은_그대로이며_누른_채_항목에서_놓으면_고정_줄을_끈다()
 {
    let text = format!(
        "{STICKY_HEADER}\n{}\nlast",
        vec![STICKY_BODY_LINE; STICKY_BODY_LINES].join("\n")
    );
    let mut fixture = fixture_with_language(&text, "txt");
    let context = fixture.context.clone();
    context.set_os(egui::os::OperatingSystem::Mac);
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    application
        .services
        .state
        .settings
        .write()
        .editor_sticky_scroll_enabled = true;
    let view = body_view(application, &path, &fixture.tab);
    let current = application.store.views().get(view).unwrap().clone();
    let caret = application
        .store
        .documents()
        .snapshot(current.document)
        .unwrap()
        .rope
        .line_to_byte(STICKY_CARET_LINE);
    application
        .store
        .set_view_state(
            view,
            taide_native_editor::view::SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: caret,
                    head: caret,
                }],
            },
            taide_native_editor::view::ScrollPosition {
                x: 0.0,
                y: application.editor.appearance.line_height * STICKY_SCROLLED_LINES as f32,
            },
            current.folds,
        )
        .unwrap();
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    let band_id = body.with(("sticky-line", FIRST_STICKY_ROW));
    let probe = context.clone();
    wait(application, &context, "sticky line shown", move |_| {
        probe.read_response(band_id).is_some()
    });
    let point = context.read_response(band_id).unwrap().rect.center();
    let sticky = geometry(application, &context, view)
        .sticky_rect
        .expect("the App editor geometry has the sticky lines");
    assert!(sticky.contains(point));
    let label = crate::presentation::message(&application.locale, STICKY_TOGGLE_KEY, &[]);
    let before = selections(application, view);
    assert!(!text_contains(
        &paint(application, &context, Vec::new()),
        CHANGE_ALL
    ));
    paint(
        application,
        &context,
        vec![egui::Event::PointerMoved(point), secondary(point, true)],
    );
    let held = paint(application, &context, Vec::new());
    let item = text_center(&held, &label).expect("the press did not open the sticky line menu");
    assert!(
        !text_contains(&held, CHANGE_ALL),
        "the editor menu opened over the sticky line"
    );
    assert_eq!(selections(application, view), before);
    let moved = paint(application, &context, vec![egui::Event::PointerMoved(item)]);
    assert!(
        text_center(&moved, &label).is_some(),
        "chosen before the release"
    );
    paint(application, &context, vec![secondary(item, false)]);
    let gone = context.clone();
    wait(
        application,
        &context,
        "sticky lines toggled off",
        move |_| gone.read_response(band_id).is_none(),
    );
    let after = paint(application, &context, Vec::new());
    assert!(text_center(&after, &label).is_none());
    assert!(!text_contains(&after, CHANGE_ALL));
    assert_eq!(selections(application, view), before);
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(current.document)
            .unwrap()
            .rope
            .to_string(),
        text
    );
}
