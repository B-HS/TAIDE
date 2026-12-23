use super::*;
use crate::application::inlay_hints_tests::{
    body_view, fixture_with_language, fixture_with_lossy_css, key,
};
use crate::application::selection_ranges_tests::run_palette;
use taide_native_editor::view::{ScrollPosition, Selection, SelectionSet};
use taide_native_ui::editor_color_picker::Kind;

const DEADLINE: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(20);
const FRAME_SIZE: egui::Vec2 = egui::vec2(1000.0, 700.0);
const SETTLE_FRAMES: usize = 4;
const CSS: &str = "a { color: #ff0000; }\n";
const LOSSY_CSS: &[u8] = b"a { color: #ff0000; }\n/* \xff */\n";
const TYPESCRIPT: &str = "const accent = \"#00ff00\";\n";
const JSON: &str = "{\n  \"color\": \"#00ff00\"\n}\n";
const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const PICKED_POINT: egui::Vec2 = egui::vec2(10.0, 12.0);
const ORIGINAL_POINT: egui::Vec2 = egui::vec2(290.0, 12.0);
const SATURATION_TOP_LEFT: egui::Vec2 = egui::vec2(8.0, 32.0);
const INSERT_FROM_BOTTOM_RIGHT: egui::Vec2 = egui::vec2(37.0, 18.0);
const AWAY: egui::Pos2 = egui::pos2(900.0, 600.0);
const SHOW_HOVER: &str = "monaco.editor.action.showHover";
const KEYBOARD_HOVER_HOLD: Duration = Duration::from_millis(500);
const CENTER_TOLERANCE: f32 = 0.5;
const DRAG_START_OFFSET: egui::Vec2 = egui::vec2(20.0, 20.0);
const CURSOR_INSIDE_COLOR: usize = 2;
const RED_HEX: &str = "#ff0000";
const STANDALONE_PICKER: &str = "monaco.editor.action.showOrFocusStandaloneColorPicker";
const TRAILING_LINES: usize = 200;
const SCROLLED_LINES: usize = 100;

fn picker_focused(context: &egui::Context, view: ViewId) -> bool {
    taide_native_ui::editor_color_picker::has_focus(
        context,
        egui::Id::new(("native-editor-color-picker", view)),
    )
}

fn picker_drawn(context: &egui::Context, view: ViewId) -> bool {
    context.memory(|memory| {
        memory.areas().visible_last_frame(&egui::LayerId::new(
            egui::Order::Foreground,
            egui::Id::new(("native-editor-color-picker", view)),
        ))
    })
}

fn body_focused(context: &egui::Context, view: ViewId) -> bool {
    crate::editor_context_menu::body(context, view)
        .is_some_and(|body| context.memory(|memory| memory.has_focus(body)))
}

fn standalone(application: &mut NativeApplication, context: &egui::Context, view: ViewId) {
    application
        .editor_state
        .surface
        .colors
        .show_or_focus_standalone(
            context,
            &mut application.store,
            view,
            &application.services.tasks,
        )
        .unwrap();
}

fn place_cursor(application: &mut NativeApplication, view: ViewId, byte: usize) {
    let current = application.store.views().get(view).unwrap().clone();
    application
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: byte,
                    head: byte,
                }],
            },
            current.scroll,
            current.folds.clone(),
        )
        .unwrap();
}

fn frame(
    application: &mut NativeApplication,
    context: &egui::Context,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, FRAME_SIZE)),
            events,
            ..Default::default()
        },
        |ui| eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest()),
    );
    output.textures_delta.clear();
    output
}

fn frame_until(
    application: &mut NativeApplication,
    context: &egui::Context,
    phase: &str,
    ready: impl Fn(&NativeApplication, &egui::FullOutput) -> bool,
) -> egui::FullOutput {
    let deadline = std::time::Instant::now() + DEADLINE;
    loop {
        let output = frame(application, context, Vec::new());
        if ready(application, &output) {
            return output;
        }
        assert!(std::time::Instant::now() < deadline, "{phase}");
        std::thread::sleep(POLL);
    }
}

fn swatches(application: &NativeApplication, view: ViewId) -> Vec<(usize, [u8; 4], egui::Rect)> {
    application
        .editor_state
        .surface
        .links
        .geometry(view)
        .map(|geometry| geometry.color_swatches())
        .unwrap_or_default()
}

fn filled(output: &egui::FullOutput, rect: egui::Rect, fill: egui::Color32) -> bool {
    let mut pending = output
        .shapes
        .iter()
        .map(|clipped| &clipped.shape)
        .collect::<Vec<_>>();
    while let Some(shape) = pending.pop() {
        match shape {
            egui::Shape::Vec(shapes) => pending.extend(shapes),
            egui::Shape::Rect(shape)
                if shape.fill == fill
                    && (shape.rect.center() - rect.center()).length() < CENTER_TOLERANCE =>
            {
                return true;
            }
            _ => {}
        }
    }
    false
}

fn press(position: egui::Pos2, pressed: bool) -> egui::Event {
    egui::Event::PointerButton {
        pos: position,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    }
}

fn click(application: &mut NativeApplication, context: &egui::Context, position: egui::Pos2) {
    frame(
        application,
        context,
        vec![egui::Event::PointerMoved(position)],
    );
    frame(application, context, vec![press(position, true)]);
    frame(application, context, vec![press(position, false)]);
}

fn text(application: &NativeApplication, document: DocumentId) -> String {
    application
        .store
        .documents()
        .snapshot(document)
        .unwrap()
        .rope
        .to_string()
}

fn picker_rect(application: &NativeApplication, view: ViewId) -> egui::Rect {
    application
        .editor_state
        .surface
        .colors
        .model(view)
        .and_then(|(_, rect, _)| rect)
        .unwrap()
}

fn label(application: &NativeApplication, view: ViewId) -> String {
    application
        .editor_state
        .surface
        .colors
        .model(view)
        .and_then(|(model, _, _)| {
            model
                .presentation()
                .map(|presentation| presentation.label.clone())
        })
        .unwrap()
}

fn open_from_swatch(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
) -> egui::Rect {
    frame_until(application, context, "견본", |application, _| {
        !swatches(application, view).is_empty()
    });
    let (_, _, swatch) = swatches(application, view)[0];
    click(application, context, swatch.center());
    frame_until(application, context, "선택기", |application, _| {
        application
            .editor_state
            .surface
            .colors
            .model(view)
            .is_some_and(|(_, rect, _)| rect.is_some())
    });
    picker_rect(application, view)
}

#[test]
fn 실제_app_css_색_앞에_견본을_그리고_견본_클릭_선택기의_표현_순환은_한번씩_편집하며_undo는_한단계씩_되돌린다()
 {
    let mut fixture = fixture_with_language(CSS, "css");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    let output = frame_until(application, &context, "css 견본", |application, _| {
        !swatches(application, view).is_empty()
    });
    let found = swatches(application, view);
    assert_eq!(found.len(), 1);
    let (byte, color, rect) = found[0];
    assert_eq!((byte, color), (CSS.find('#').unwrap(), RED));
    let output = if filled(&output, rect, egui::Color32::from_rgb(255, 0, 0)) {
        output
    } else {
        frame(application, &context, Vec::new())
    };
    assert!(filled(&output, rect, egui::Color32::from_rgb(255, 0, 0)));
    let picker = open_from_swatch(application, &context, view);
    let (_, _, kind) = application.editor_state.surface.colors.model(view).unwrap();
    assert_eq!(kind, Kind::Hover);
    assert_eq!(label(application, view), "#ff0000");
    for expected in ["hsl(0, 100%, 50%)", "hwb(0 0% 0%)", "rgb(255, 0, 0)"] {
        click(application, &context, picker.min + PICKED_POINT);
        assert_eq!(
            text(application, document),
            CSS.replace("#ff0000", expected)
        );
        assert_eq!(label(application, view), expected);
    }
    frame_until(
        application,
        &context,
        "색을 바꾼 탭의 저장 안 됨",
        |application, _| {
            application
                .services
                .state
                .layouts
                .read()
                .values()
                .flat_map(taide_layout::service::all_roots)
                .flat_map(crate::tabs::tabs_in)
                .any(|tab| tab.id == fixture.tab && tab.dirty)
        },
    );
    assert!(application.store.undo(document).unwrap());
    assert_eq!(
        text(application, document),
        CSS.replace("#ff0000", "hwb(0 0% 0%)")
    );
    frame(application, &context, Vec::new());
    assert!(!application.editor_state.surface.colors.is_visible(view));
}

#[test]
fn 실제_app_색을_바꾸며_위쪽의_자동_들여쓰기를_비워도_다음_표현은_같은_색을_바꾼다() {
    const ABOVE: &str = "a {\n    top: 0;";
    const BELOW: &str = "\n    color: #ff0000;\n}\n";
    const INDENT: taide_native_editor::indent::IndentOptions =
        taide_native_editor::indent::IndentOptions {
            tab_size: 4,
            insert_spaces: true,
        };
    let mut fixture = fixture_with_language(&format!("{ABOVE}{BELOW}"), "css");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    place_cursor(application, view, ABOVE.len());
    taide_native_editor::editing::insert_line_break(&mut application.store, view, INDENT).unwrap();
    assert_eq!(text(application, document), format!("{ABOVE}\n    {BELOW}"));
    let color = text(application, document).find('#').unwrap();
    place_cursor(application, view, color);
    let picker = open_from_swatch(application, &context, view);
    for expected in ["hsl(0, 100%, 50%)", "hwb(0 0% 0%)"] {
        click(application, &context, picker.min + PICKED_POINT);
        assert_eq!(
            text(application, document),
            format!("{ABOVE}\n{}", BELOW.replace("#ff0000", expected))
        );
    }
}

#[test]
fn 실제_app_선택기의_채도상자_끌기는_놓을_때_한번_편집하고_원래색_클릭은_원래색으로_되돌린다() {
    let mut fixture = fixture_with_language(CSS, "css");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    let picker = open_from_swatch(application, &context, view);
    let start = picker.min + SATURATION_TOP_LEFT + DRAG_START_OFFSET;
    let end = picker.min + SATURATION_TOP_LEFT;
    frame(
        application,
        &context,
        vec![egui::Event::PointerMoved(start)],
    );
    frame(application, &context, vec![press(start, true)]);
    frame(application, &context, vec![egui::Event::PointerMoved(end)]);
    assert_eq!(text(application, document), CSS);
    assert_eq!(label(application, view), "#ffffff");
    frame(application, &context, vec![press(end, false)]);
    assert_eq!(
        text(application, document),
        CSS.replace("#ff0000", "#ffffff")
    );
    click(application, &context, picker.min + ORIGINAL_POINT);
    assert_eq!(text(application, document), CSS);
    assert!(application.store.undo(document).unwrap());
    assert_eq!(
        text(application, document),
        CSS.replace("#ff0000", "#ffffff")
    );
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), CSS);
}

#[test]
fn 실제_app_색_위에_머물면_선택기가_열리고_벗어나면_닫히며_다른_편집은_선택기를_닫는다() {
    let mut fixture = fixture_with_language(CSS, "css");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    frame_until(application, &context, "견본", |application, _| {
        !swatches(application, view).is_empty()
    });
    let (_, _, swatch) = swatches(application, view)[0];
    let over_color = swatch.right_center() + egui::vec2(swatch.width(), 0.0);
    frame(
        application,
        &context,
        vec![egui::Event::PointerMoved(over_color)],
    );
    frame_until(
        application,
        &context,
        "hover 선택기",
        |application, _| application.editor_state.surface.colors.is_visible(view),
    );
    frame(application, &context, vec![egui::Event::PointerMoved(AWAY)]);
    frame_until(application, &context, "hover 닫힘", |application, _| {
        !application.editor_state.surface.colors.is_visible(view)
    });
    open_from_swatch(application, &context, view);
    let snapshot = application.store.documents().snapshot(document).unwrap();
    application
        .store
        .apply(
            document,
            taide_native_editor::store::Transaction {
                revision: snapshot.revision,
                edits: vec![taide_native_editor::document::Edit {
                    bytes: 0..0,
                    text: "b ".into(),
                }],
                group: taide_native_editor::document::UndoGroup(snapshot.revision),
                origin: None,
                selection_after: None,
            },
        )
        .unwrap();
    frame(application, &context, Vec::new());
    assert!(!application.editor_state.surface.colors.is_visible(view));
}

#[test]
fn 실제_app_ts는_기본_공급자로_문자열_안_색에도_견본을_그리고_json은_내장_공급자가_있어_기본_견본이_없다()
 {
    #[cfg(target_os = "macos")]
    let _turn = crate::editor_typescript::tests::exclusive_engine_test();
    let mut fixture = fixture_with_language(TYPESCRIPT, "ts");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    frame_until(application, &context, "ts 견본", |application, _| {
        !swatches(application, view).is_empty()
    });
    let found = swatches(application, view);
    assert_eq!(
        found
            .iter()
            .map(|(byte, color, _)| (*byte, *color))
            .collect::<Vec<_>>(),
        [(TYPESCRIPT.find('#').unwrap(), GREEN)]
    );
    let picker = open_from_swatch(application, &context, view);
    assert_eq!(label(application, view), "#00ff00");
    click(application, &context, picker.min + PICKED_POINT);
    let document = application.store.views().get(view).unwrap().document;
    assert_eq!(
        text(application, document),
        TYPESCRIPT.replace("#00ff00", "rgb(0, 255, 0)")
    );
    drop(fixture);

    let mut fixture = fixture_with_language(JSON, "json");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    frame_until(
        application,
        &context,
        "json 색 계산",
        |application, _| {
            application
                .editor_state
                .surface
                .links
                .geometry(view)
                .is_some()
                && !application
                    .editor_state
                    .surface
                    .colors
                    .is_computing(document)
        },
    );
    for _ in 0..SETTLE_FRAMES {
        frame(application, &context, Vec::new());
        assert!(swatches(application, view).is_empty());
    }
}

#[test]
fn 실제_app_읽기_전용_문서는_견본과_선택기를_보이지만_색을_바꿔도_편집하지_않는다() {
    let mut fixture = fixture_with_lossy_css(CSS, LOSSY_CSS);
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    let disk = String::from_utf8_lossy(LOSSY_CSS).into_owned();
    let snapshot = application.store.documents().snapshot(document).unwrap();
    assert!(snapshot.metadata.read_only);
    assert_eq!(text(application, document), disk);
    let picker = open_from_swatch(application, &context, view);
    click(application, &context, picker.min + PICKED_POINT);
    assert_eq!(label(application, view), "hsl(0, 100%, 50%)");
    assert_eq!(text(application, document), disk);
}

#[test]
fn 실제_app_독립_색_선택기는_선택을_색으로_맞추고_교체_버튼에서만_편집하며_esc는_편집없이_닫는다() {
    let mut fixture = fixture_with_language(CSS, "css");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    frame_until(application, &context, "견본", |application, _| {
        !swatches(application, view).is_empty()
    });
    let inside = CSS.find('#').unwrap() + 2;
    let current = application.store.views().get(view).unwrap().clone();
    application
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: inside,
                    head: inside,
                }],
            },
            current.scroll,
            current.folds.clone(),
        )
        .unwrap();
    standalone(application, &context, view);
    frame_until(
        application,
        &context,
        "독립 선택기",
        |application, _| {
            application
                .editor_state
                .surface
                .colors
                .model(view)
                .is_some_and(|(_, rect, _)| rect.is_some())
        },
    );
    let start = CSS.find('#').unwrap();
    let selection = &application.store.views().get(view).unwrap().selection;
    assert_eq!(
        (selection.selections[0].anchor, selection.selections[0].head),
        (start, start + "#ff0000".len())
    );
    let (_, _, kind) = application.editor_state.surface.colors.model(view).unwrap();
    assert_eq!(
        kind,
        Kind::Standalone {
            found_in_editor: true
        }
    );
    let picker = picker_rect(application, view);
    click(application, &context, picker.min + PICKED_POINT);
    assert_eq!(text(application, document), CSS);
    click(application, &context, picker.max - INSERT_FROM_BOTTOM_RIGHT);
    assert_eq!(
        text(application, document),
        CSS.replace("#ff0000", "hsl(0, 100%, 50%)")
    );
    frame(application, &context, Vec::new());
    assert!(!application.editor_state.surface.colors.is_visible(view));

    standalone(application, &context, view);
    frame_until(
        application,
        &context,
        "본문 초점의 독립 선택기",
        |application, _| application.editor_state.surface.colors.is_visible(view),
    );
    frame(application, &context, Vec::new());
    assert!(!picker_focused(&context, view));
    assert!(body_focused(&context, view));
    let selection = application
        .store
        .views()
        .get(view)
        .unwrap()
        .selection
        .clone();
    frame(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    frame(application, &context, Vec::new());
    assert!(!application.editor_state.surface.colors.is_visible(view));
    assert_eq!(
        application.store.views().get(view).unwrap().selection,
        selection
    );

    standalone(application, &context, view);
    frame_until(
        application,
        &context,
        "독립 선택기 다시 열림",
        |application, _| application.editor_state.surface.colors.is_visible(view),
    );
    standalone(application, &context, view);
    frame_until(
        application,
        &context,
        "독립 선택기 초점",
        |application, _| {
            application.editor_state.surface.colors.is_visible(view)
                && picker_focused(&context, view)
        },
    );
    frame(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    frame(application, &context, Vec::new());
    assert!(!application.editor_state.surface.colors.is_visible(view));
    assert_eq!(
        text(application, document),
        CSS.replace("#ff0000", "hsl(0, 100%, 50%)")
    );

    standalone(application, &context, view);
    frame_until(
        application,
        &context,
        "독립 선택기 다시",
        |application, _| {
            application
                .editor_state
                .surface
                .colors
                .model(view)
                .is_some_and(|(_, rect, _)| rect.is_some())
        },
    );
    let (_, _, swatch) = swatches(application, view)[0];
    frame(
        application,
        &context,
        vec![egui::Event::PointerMoved(swatch.center())],
    );
    frame(application, &context, Vec::new());
    assert!(!application.editor_state.surface.colors.is_visible(view));
}

#[test]
fn 실제_app_커서가_색_위일때_show_hover는_선택기를_열고_마우스가_벗어나도_유지한다() {
    let mut fixture = fixture_with_language(CSS, "css");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    frame_until(application, &context, "견본", |application, _| {
        !swatches(application, view).is_empty()
    });
    let inside = CSS.find('#').unwrap() + 2;
    let current = application.store.views().get(view).unwrap().clone();
    application
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: inside,
                    head: inside,
                }],
            },
            current.scroll,
            current.folds.clone(),
        )
        .unwrap();
    frame(application, &context, vec![egui::Event::PointerMoved(AWAY)]);
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    run_palette(application, &context, SHOW_HOVER);
    frame_until(
        application,
        &context,
        "키보드 hover 선택기",
        |application, _| application.editor_state.surface.colors.is_visible(view),
    );
    let (_, _, kind) = application.editor_state.surface.colors.model(view).unwrap();
    assert_eq!(kind, Kind::Hover);
    assert_eq!(label(application, view), "#ff0000");
    let deadline = std::time::Instant::now() + KEYBOARD_HOVER_HOLD;
    while std::time::Instant::now() < deadline {
        frame(application, &context, Vec::new());
        assert!(application.editor_state.surface.colors.is_visible(view));
        std::thread::sleep(POLL);
    }
}

#[test]
fn 실제_app_독립_색_선택기는_열때마다_색을_새로_구해_견본_상한_밖의_색도_교체로_열고_연_때의_커서에_붙는다()
 {
    let source = CSS.repeat(crate::editor_colors::DECORATOR_LIMIT + 1);
    let mut fixture = fixture_with_language(&source, "css");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    frame_until(application, &context, "견본", |application, _| {
        !swatches(application, view).is_empty()
    });
    let last = source.rfind('#').unwrap();
    let inside = last + CURSOR_INSIDE_COLOR;
    place_cursor(application, view, inside);
    application
        .store
        .request_selection_reveal(view, inside..inside, true)
        .unwrap();
    frame_until(application, &context, "마지막 색", |application, _| {
        application
            .editor_state
            .surface
            .links
            .geometry(view)
            .and_then(|geometry| geometry.caret_rect(inside))
            .is_some()
    });
    let caret = application
        .editor_state
        .surface
        .links
        .geometry(view)
        .and_then(|geometry| geometry.caret_rect(inside))
        .unwrap();
    standalone(application, &context, view);
    frame_until(
        application,
        &context,
        "마지막 색 독립 선택기",
        |application, _| {
            application
                .editor_state
                .surface
                .colors
                .model(view)
                .is_some_and(|(_, rect, _)| rect.is_some())
        },
    );
    let (_, _, kind) = application.editor_state.surface.colors.model(view).unwrap();
    assert_eq!(
        kind,
        Kind::Standalone {
            found_in_editor: true
        }
    );
    let selection = &application.store.views().get(view).unwrap().selection;
    assert_eq!(
        (selection.selections[0].anchor, selection.selections[0].head),
        (last, last + RED_HEX.len())
    );
    assert_eq!(label(application, view), RED_HEX);
    assert!((picker_rect(application, view).left() - caret.left()).abs() < CENTER_TOLERANCE);
    assert_eq!(text(application, document), source);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_app_팔레트의_독립_색_선택기는_처음에_focus없이_열고_다시_실행하면_같은_선택기로_focus를_옮기며_esc는_선택을_두고_닫는다()
 {
    let mut fixture = fixture_with_language(CSS, "css");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    frame_until(application, &context, "견본", |application, _| {
        !swatches(application, view).is_empty()
    });
    let start = CSS.find('#').unwrap();
    place_cursor(application, view, start + CURSOR_INSIDE_COLOR);
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    let color_selection = |application: &NativeApplication| {
        let selection = &application.store.views().get(view).unwrap().selection;
        (
            selection.selections.len(),
            selection.selections[0].anchor,
            selection.selections[0].head,
        )
    };

    run_palette(application, &context, STANDALONE_PICKER);
    frame_until(
        application,
        &context,
        "팔레트 독립 선택기",
        |application, _| {
            application
                .editor_state
                .surface
                .colors
                .model(view)
                .is_some_and(|(_, rect, _)| rect.is_some())
        },
    );
    let (_, _, kind) = application.editor_state.surface.colors.model(view).unwrap();
    assert_eq!(
        kind,
        Kind::Standalone {
            found_in_editor: true
        }
    );
    assert_eq!(label(application, view), RED_HEX);
    assert_eq!(
        color_selection(application),
        (1, start, start + RED_HEX.len())
    );
    for _ in 0..SETTLE_FRAMES {
        frame(application, &context, Vec::new());
        assert!(application.editor_state.surface.colors.is_visible(view));
        assert!(!picker_focused(&context, view));
    }
    assert!(picker_drawn(&context, view));

    application.commands_state.palette.open(
        &context,
        taide_native_ui::command_registry::PaletteEntry::Commands,
    );
    for _ in 0..SETTLE_FRAMES {
        frame(application, &context, Vec::new());
        assert!(application.editor_state.surface.colors.is_visible(view));
        assert!(!picker_drawn(&context, view));
    }
    assert!(
        application
            .commands_state
            .palette
            .inspection()
            .has_input_focus
    );
    frame(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    assert!(!application.commands_state.palette.is_open());
    frame(application, &context, Vec::new());
    assert!(application.editor_state.surface.colors.is_visible(view));
    assert!(picker_drawn(&context, view));
    assert!(!picker_focused(&context, view));
    assert_eq!(
        color_selection(application),
        (1, start, start + RED_HEX.len())
    );

    run_palette(application, &context, STANDALONE_PICKER);
    assert!(application.editor_state.surface.colors.is_visible(view));
    frame_until(
        application,
        &context,
        "팔레트 독립 선택기 초점",
        |application, _| {
            application.editor_state.surface.colors.is_visible(view)
                && picker_focused(&context, view)
        },
    );
    assert_eq!(label(application, view), RED_HEX);
    assert_eq!(
        color_selection(application),
        (1, start, start + RED_HEX.len())
    );
    frame(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    frame(application, &context, Vec::new());
    assert!(!application.editor_state.surface.colors.is_visible(view));
    assert!(body_focused(&context, view));
    assert_eq!(
        color_selection(application),
        (1, start, start + RED_HEX.len())
    );
    assert_eq!(text(application, document), CSS);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_app_화면_밖의_독립_색_선택기는_다시_실행해도_focus없이_남고_화면에_돌아오면_다시_그린다() {
    let source = format!("{CSS}{}", "\n".repeat(TRAILING_LINES));
    let mut fixture = fixture_with_language(&source, "css");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    frame_until(application, &context, "견본", |application, _| {
        !swatches(application, view).is_empty()
    });
    place_cursor(
        application,
        view,
        CSS.find('#').unwrap() + CURSOR_INSIDE_COLOR,
    );
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    let scroll = |application: &mut NativeApplication, y: f32| {
        let current = application.store.views().get(view).unwrap().clone();
        application
            .store
            .set_view_state(
                view,
                current.selection,
                ScrollPosition { x: 0.0, y },
                current.folds,
            )
            .unwrap();
    };

    standalone(application, &context, view);
    frame_until(
        application,
        &context,
        "독립 선택기",
        |application, _| {
            application.editor_state.surface.colors.is_visible(view) && picker_drawn(&context, view)
        },
    );
    let line_height = application.editor.appearance.line_height;
    scroll(application, line_height * SCROLLED_LINES as f32);
    for _ in 0..SETTLE_FRAMES {
        frame(application, &context, Vec::new());
    }
    assert!(application.editor_state.surface.colors.is_visible(view));
    assert!(!picker_drawn(&context, view));

    standalone(application, &context, view);
    for _ in 0..SETTLE_FRAMES {
        frame(application, &context, Vec::new());
        assert!(application.editor_state.surface.colors.is_visible(view));
        assert!(!picker_focused(&context, view));
    }

    scroll(application, 0.0);
    frame_until(
        application,
        &context,
        "화면에 돌아온 독립 선택기",
        |_, _| picker_drawn(&context, view),
    );
    assert!(application.editor_state.surface.colors.is_visible(view));
    assert!(!picker_focused(&context, view));
    standalone(application, &context, view);
    frame_until(
        application,
        &context,
        "독립 선택기 초점",
        |application, _| {
            application.editor_state.surface.colors.is_visible(view)
                && picker_focused(&context, view)
        },
    );
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_app_다른_탭으로_가려진_편집기의_선택기는_닫고_새_편집기에서_열며_닫은_문서의_색_항목과_작업을_회수한다()
 {
    let mut fixture = fixture_with_language(CSS, "css");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let project = fixture.project.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    open_from_swatch(application, &context, view);
    assert!(application.editor_state.surface.colors.is_visible(view));
    let pane = application.controller.snapshot().layouts[&project]
        .focused_pane
        .clone();
    let (tab, untitled_document, untitled_view) = crate::application::json_tests::new_untitled(
        application,
        &context,
        &project,
        &pane,
        CSS,
        "css",
    );
    open_from_swatch(application, &context, untitled_view);
    assert!(!application.editor_state.surface.colors.is_visible(view));
    assert!(
        application
            .editor_state
            .surface
            .colors
            .is_visible(untitled_view)
    );
    assert!(application.submit(crate::host::HostCommand::Editor(
        crate::domains::editor::Command::CloseTab {
            tab: tab.clone(),
            discard: true,
        }
    )));
    frame_until(
        application,
        &context,
        "untitled 닫힘",
        |application, _| {
            !application.untitled.contains_key(&tab)
                && !application
                    .editor_state
                    .surface
                    .colors
                    .has_document(untitled_document)
        },
    );
    assert!(
        !application
            .editor_state
            .surface
            .colors
            .is_visible(untitled_view)
    );
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}
