use eframe::egui;
use taide_model::ids::PaneId;
use taide_native_editor::view::ViewId;

use crate::application::NativeApplication;
use crate::application::inlay_hints_tests::{body_view, fixture_with_language, key, paint};

const TEXT: &str = "alpha beta\ngamma delta\n";
const MARKDOWN: &str = "plain words [linked](https://example.com/cursor)\n";
const PLAIN: &str = "plain words ";
const LINKED: &str = "linked";
const CLOSE_GLYPH: &str = "\u{ea76}";
const GEOMETRY_FRAMES: usize = 16;
const SLIDE_FRAMES: usize = 16;
const FIND_BOTTOM: f32 = 37.0;
const WIDE_WORDS: usize = 200;
const DOCUMENT_LINES: usize = 200;
const STICKY_LINES: f32 = 5.0;
const OUTSIDE: f32 = 10.0;
const SCROLL_FRAMES: usize = 10;

fn hover_cursor(
    application: &mut NativeApplication,
    context: &egui::Context,
    position: egui::Pos2,
) -> egui::CursorIcon {
    paint(
        application,
        context,
        vec![egui::Event::PointerMoved(position)],
    );
    paint(application, context, Vec::new())
        .platform_output
        .cursor_icon
}

fn editor_rect(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
) -> egui::Rect {
    for _ in 0..GEOMETRY_FRAMES {
        paint(application, context, Vec::new());
        if let Some(geometry) = application.editor_state.surface.links.geometry(view) {
            return geometry.rect;
        }
    }
    panic!("편집기를 배치하지 않았습니다");
}

fn toggle_preview(application: &mut NativeApplication, context: &egui::Context, pane: &PaneId) {
    let position = application
        .editor_state
        .editor_markdown
        .geometry(context.viewport_id(), pane)
        .0
        .center();
    for pressed in [true, false] {
        paint(
            application,
            context,
            vec![
                egui::Event::PointerMoved(position),
                egui::Event::PointerButton {
                    pos: position,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    }
    paint(application, context, Vec::new());
}

fn preview_label_center(output: &egui::FullOutput, preview: egui::Rect, label: &str) -> egui::Pos2 {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text)
                if text.galley.job.text == label && preview.contains(text.pos) =>
            {
                text.galley
                    .rows
                    .iter()
                    .flat_map(|row| {
                        row.glyphs
                            .iter()
                            .filter(|glyph| !glyph.chr.is_whitespace())
                            .map(move |glyph| {
                                glyph
                                    .logical_rect()
                                    .translate(text.pos.to_vec2() + row.pos.to_vec2())
                            })
                    })
                    .reduce(egui::Rect::union)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("미리보기에 {label} 를 그리지 않았습니다"))
        .center()
}

#[test]
fn 실제_app의_찾기_위젯_닫기_버튼은_손가락이다() {
    let mut fixture = fixture_with_language(TEXT, "txt");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    let closed = editor_rect(application, &context, view);
    let command = egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND;
    paint(application, &context, key(egui::Key::F, command));
    let open = editor_rect(application, &context, view);
    assert!(
        application
            .editor_state
            .editor_find
            .get(&view)
            .is_some_and(|find| find.visible)
    );
    assert_eq!(open, closed);
    for _ in 0..SLIDE_FRAMES {
        paint(application, &context, Vec::new());
    }
    let output = paint(application, &context, Vec::new());
    let close = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text)
                if text.galley.text() == CLOSE_GLYPH
                    && (open.top()..open.top() + FIND_BOTTOM).contains(&text.pos.y)
                    && text.pos.x > open.left() =>
            {
                Some(egui::Rect::from_min_size(text.pos, text.galley.size()).center())
            }
            _ => None,
        })
        .expect("찾기 위젯 닫기 버튼");
    assert_eq!(
        hover_cursor(application, &context, close),
        egui::CursorIcon::PointingHand
    );
}

#[test]
fn 실제_app의_markdown_미리보기_글자는_화살표이고_링크는_손가락이다() {
    let mut fixture = fixture_with_language(MARKDOWN, "md");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let pane = application
        .store
        .views()
        .get(view)
        .unwrap()
        .key
        .pane
        .clone();
    editor_rect(application, &context, view);
    toggle_preview(application, &context, &pane);
    let output = paint(application, &context, Vec::new());
    let preview = application
        .editor_state
        .editor_markdown
        .geometry(context.viewport_id(), &pane)
        .2
        .expect("미리보기 영역");
    let plain = preview_label_center(&output, preview, PLAIN);
    let linked = preview_label_center(&output, preview, LINKED);
    assert_eq!(
        hover_cursor(application, &context, plain),
        egui::CursorIcon::Default
    );
    assert_eq!(
        hover_cursor(application, &context, linked),
        egui::CursorIcon::PointingHand
    );
}

fn long_document() -> String {
    std::iter::once("wide ".repeat(WIDE_WORDS))
        .chain((0..DOCUMENT_LINES).map(|line| format!("line {line}")))
        .collect::<Vec<_>>()
        .join("\n")
}

fn caret_rect(application: &NativeApplication, view: ViewId) -> Option<egui::Rect> {
    let current = application.store.views().get(view)?;
    let head = current.selection.selections[current.selection.primary].head;
    application
        .editor_state
        .surface
        .links
        .geometry(view)?
        .caret_rect(head)
}

fn scroll_y(application: &NativeApplication, view: ViewId) -> f32 {
    application.store.views().get(view).unwrap().scroll.y
}

#[test]
fn 실제_app의_커서는_화살표와_입력_뒤에_고정_줄과_가로_막대에_가리지_않게_드러난다() {
    let mut fixture = fixture_with_language(&long_document(), "txt");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    let rect = editor_rect(application, &context, view);
    let room = application.editor.appearance.line_height * STICKY_LINES;
    let line = application.editor.appearance.line_height;
    for _ in 0..DOCUMENT_LINES / 2 {
        paint(
            application,
            &context,
            key(egui::Key::ArrowDown, egui::Modifiers::NONE),
        );
    }
    paint(application, &context, vec![egui::Event::Text("x".into())]);
    paint(application, &context, Vec::new());
    let caret = caret_rect(application, view).unwrap();
    assert!(
        (rect.bottom() - caret.bottom() - room).abs() < line,
        "{rect:?} {caret:?}"
    );
    for _ in 0..(rect.height() / line) as usize {
        paint(
            application,
            &context,
            key(egui::Key::ArrowUp, egui::Modifiers::NONE),
        );
    }
    paint(application, &context, Vec::new());
    let caret = caret_rect(application, view).unwrap();
    assert!(
        (caret.top() - rect.top() - room).abs() < line,
        "{rect:?} {caret:?}"
    );
}

#[test]
fn 실제_app에서_본문을_아래_밖으로_끌면_스크롤하며_선택하고_놓으면_멈춘다() {
    let mut fixture = fixture_with_language(&long_document(), "txt");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let rect = editor_rect(application, &context, view);
    let button = |pos, pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    let from = rect.center();
    let outside = egui::pos2(from.x, rect.bottom() + OUTSIDE);
    paint(application, &context, vec![egui::Event::PointerMoved(from)]);
    paint(application, &context, vec![button(from, true)]);
    paint(
        application,
        &context,
        vec![egui::Event::PointerMoved(outside)],
    );
    let mut scrolled = scroll_y(application, view);
    for _ in 0..3 {
        for _ in 0..SCROLL_FRAMES {
            paint(application, &context, Vec::new());
        }
        let next = scroll_y(application, view);
        assert!(next > scrolled, "{scrolled} {next}");
        scrolled = next;
    }
    paint(application, &context, vec![button(outside, false)]);
    paint(application, &context, Vec::new());
    let stopped = scroll_y(application, view);
    for _ in 0..SCROLL_FRAMES {
        paint(application, &context, Vec::new());
    }
    assert_eq!(scroll_y(application, view), stopped);
    let selection = application
        .store
        .views()
        .get(view)
        .unwrap()
        .selection
        .selections[0];
    let lines = application
        .store
        .documents()
        .snapshot(application.files[&path].id)
        .unwrap()
        .rope;
    let selected = lines.byte_to_line(selection.head) - lines.byte_to_line(selection.anchor);
    let line = application.editor.appearance.line_height;
    assert!(selected as f32 > rect.height() / line, "{selected}");
}
