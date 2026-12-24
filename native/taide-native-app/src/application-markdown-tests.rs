use super::inlay_hints_tests::{
    Fixture, body_view, fixture_with_view_state, key, paint, text_contains, wait,
};
use super::*;

const ORIGINAL: &str = "# Markdown heading\n\n**live preview** and `code`\n\n<ul><li type='A' value='27'>first item</li></ul>\n\n<h2>HTML preview heading</h2>\n\n<ol start='-1'><li>first ordered</li><li>second ordered</li></ol>\n\n<ol reversed type='a'><li type='A'>reverse first</li><li type='i' value='-4'>reset</li><li type='I'>reverse last</li></ol>\n\n<table><caption>Spanning caption</caption><tfoot><tr><td colspan='3'>footer data</td></tr></tfoot><thead><tr><th colspan='3'>group head</th></tr></thead><tbody><tr><td colspan='2'>longer content<img src='./diagram.png' width='80' height='40' alt='table image'></td><td rowspan='2'>tall data</td></tr><tr><td>first</td><td>second</td></tr></tbody></table>\n\n<img src='./diagram.png' width='800' height='400' alt='owned image'>\n";
const UPDATED: &str = "# Updated heading\n\nchanged body";
const IMAGE_SIZE: [u32; 2] = [2, 1];
const IMAGE_PIXELS: &[u8] = &[255, 0, 0, 255, 0, 255, 0, 255];
const EXCESSIVE_NESTING: usize = 256;
const CHANGED_EDITOR_FONT_SIZE: u32 = 30;
const PREVIEW_HEADING_SIZE: f32 = 24.0;
const CHANGED_THEME: &str = "vscode-light-modern";
const SCROLL_PARAGRAPHS: usize = 80;
const SCROLL_DELTA: f32 = 180.0;
const SETTLE_FRAMES: usize = 16;
const INVALID_UTF8: u8 = 0xff;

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

fn scroll_at(application: &mut NativeApplication, context: &egui::Context, position: egui::Pos2) {
    paint(
        application,
        context,
        vec![egui::Event::PointerMoved(position)],
    );
    paint(
        application,
        context,
        vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -SCROLL_DELTA),
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::NONE,
        }],
    );
    for _ in 0..SETTLE_FRAMES {
        paint(application, context, Vec::new());
    }
}

fn preview_text_contains(
    application: &NativeApplication,
    context: &egui::Context,
    pane: &PaneId,
    output: &egui::FullOutput,
    label: &str,
) -> bool {
    let Some(rect) = application
        .editor_state
        .editor_markdown
        .geometry(context.viewport_id(), pane)
        .2
    else {
        return false;
    };
    output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.pos.x >= rect.left() && shape.clip_rect.intersects(rect) && text.galley.job.text == label))
}

#[test]
fn 실제_markdown_같은_문서_앵커는_미리보기만_대상_블록으로_scroll하고_kbd는_박스없이_monospace다() {
    const TARGET: &str = "Anchor target";
    const JUMP: &str = "jump to target";
    const BACK: &str = "back to top";
    const POSITION_TOLERANCE: f32 = 1.0;
    let content = format!(
        "[{JUMP}](#target) and <kbd>Ctrl</kbd> <code>code</code>\n\n{filler}<h2 id=\"target\">{TARGET}</h2>\n\n[{BACK}](#top)\n\n{filler}",
        filler = "filler paragraph\n\n".repeat(SCROLL_PARAGRAPHS)
    );
    let mut fixture = fixture_with_view_state(
        "--native-inlay-hints",
        false,
        |_, _, _| true,
        None,
        "original rust",
    );
    let path = PathBuf::from(&fixture.path).with_file_name("anchors.md");
    std::fs::write(&path, &content).unwrap();
    let path = path.to_str().unwrap().to_owned();
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: fixture.project.clone(),
            pane: None,
            path: path.clone(),
            preview: false,
        }
    )));
    wait(application, context, "anchor live view", |application| {
        application.files.get(&path).is_some_and(|document| {
            application
                .store
                .views()
                .for_document(document.id)
                .next()
                .is_some()
        })
    });
    let document = application.files[&path].id;
    let key = application
        .store
        .views()
        .for_document(document)
        .next()
        .unwrap()
        .key
        .clone();
    paint(application, context, Vec::new());
    toggle_preview(application, context, &key.pane);
    let output = paint(application, context, Vec::new());
    let preview = application
        .editor_state
        .editor_markdown
        .geometry(context.viewport_id(), &key.pane)
        .2
        .unwrap();
    let text = |output: &egui::FullOutput, label: &str| {
        output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text)
                if text.galley.job.text == label && text.pos.x >= preview.left() =>
            {
                Some((
                    text.galley
                        .rows
                        .iter()
                        .fold(egui::Rect::NOTHING, |rect, row| {
                            rect.union(row.rect_without_leading_space())
                        })
                        .translate(text.pos.to_vec2()),
                    text.galley.job.sections[0].format.font_id.family.clone(),
                ))
            }
            _ => None,
        })
    };
    let is_boxed = |output: &egui::FullOutput, label: &str| {
        let (rect, _) = text(output, label).unwrap();
        output.shapes.iter().any(|shape| {
            matches!(&shape.shape, egui::Shape::Rect(box_shape) if box_shape.fill.a() > 0 && box_shape.rect.contains(rect.center()) && box_shape.rect.width() < preview.width())
        })
    };
    assert_eq!(
        text(&output, "Ctrl").unwrap().1,
        egui::FontFamily::Monospace
    );
    assert!(!is_boxed(&output, "Ctrl"));
    assert!(is_boxed(&output, "code"));
    let files = application.files.len();
    let editor_scroll_of = |application: &NativeApplication| {
        application
            .store
            .views()
            .for_document(document)
            .next()
            .unwrap()
            .scroll
            .clone()
    };
    let editor_scroll = editor_scroll_of(application);
    let click = |application: &mut NativeApplication, position: egui::Pos2| {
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
        for _ in 0..SETTLE_FRAMES {
            paint(application, context, Vec::new());
        }
        paint(application, context, Vec::new())
    };
    let output = click(application, text(&output, JUMP).unwrap().0.center());
    let (offset, inner) = application
        .editor_state
        .editor_markdown
        .scroll(context.viewport_id(), &key.pane);
    assert!(offset.y > 0.0);
    let (target, _) = text(&output, TARGET).unwrap();
    assert!(
        (target.top() - inner.top()).abs() < POSITION_TOLERANCE,
        "target={target:?} inner={inner:?}"
    );
    assert_eq!(editor_scroll_of(application), editor_scroll);
    let output = click(application, text(&output, BACK).unwrap().0.center());
    assert_eq!(
        application
            .editor_state
            .editor_markdown
            .scroll(context.viewport_id(), &key.pane)
            .0
            .y,
        0.0
    );
    assert!(text(&output, JUMP).is_some());
    assert_eq!(editor_scroll_of(application), editor_scroll);
    assert_eq!(application.files.len(), files);
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        content
    );
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_markdown_표_미리보기는_table_row_머리_셀_데이터_셀_접근성_노드를_노출한다() {
    use egui::accesskit::Role;
    const CONTENT: &str = "| head one | head two |\n| --- | --- |\n| cell one | cell two |\n";
    const ROW_COUNT: usize = 2;
    const COLUMN_COUNT: usize = 2;
    let mut fixture = fixture_with_view_state(
        "--native-inlay-hints",
        false,
        |_, _, _| true,
        None,
        "original rust",
    );
    let path = PathBuf::from(&fixture.path).with_file_name("table-roles.md");
    std::fs::write(&path, CONTENT).unwrap();
    let path = path.to_str().unwrap().to_owned();
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    context.enable_accesskit();
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: fixture.project.clone(),
            pane: None,
            path: path.clone(),
            preview: false,
        }
    )));
    wait(
        application,
        context,
        "table roles live view",
        |application| {
            application.files.get(&path).is_some_and(|document| {
                application
                    .store
                    .views()
                    .for_document(document.id)
                    .next()
                    .is_some()
            })
        },
    );
    let document = application.files[&path].id;
    let key = application
        .store
        .views()
        .for_document(document)
        .next()
        .unwrap()
        .key
        .clone();
    paint(application, context, Vec::new());
    toggle_preview(application, context, &key.pane);
    paint(application, context, Vec::new());
    let output = paint(application, context, Vec::new());
    let tree = output.platform_output.accesskit_update.as_ref().unwrap();
    let nodes = tree
        .nodes
        .iter()
        .map(|(id, node)| (*id, node))
        .collect::<HashMap<_, _>>();
    let roles = tree
        .nodes
        .iter()
        .filter(|(_, node)| {
            node.role() == Role::Table
                && node.row_count() == Some(ROW_COUNT)
                && node.column_count() == Some(COLUMN_COUNT)
        })
        .map(|(_, table)| {
            table
                .children()
                .iter()
                .map(|child| nodes[child])
                .filter(|row| row.role() == Role::Row)
                .map(|row| {
                    row.children()
                        .iter()
                        .map(|cell| nodes[cell].role())
                        .collect::<Vec<_>>()
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>();
    assert_eq!(
        roles,
        vec![vec![
            vec![Role::ColumnHeader, Role::ColumnHeader],
            vec![Role::Cell, Role::Cell],
        ]]
    );
    assert!(preview_text_contains(
        application,
        context,
        &key.pane,
        &output,
        "head one"
    ));
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        CONTENT
    );
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_markdown_표_셀은_문단_목록_코드와_중첩_표를_분리해_표시한다() {
    const CONTENT: &str = "<table><caption><p><code>first caption</code><code>second code</code><code><strong>styled</strong> plain</code></p><p>second caption</p><p><a href='https://example.com/caption'><img src='./cell.png' width='80' height='40'></a></p><ol start='9883'><li>caption list item</li></ol><ul><li><input disabled type='checkbox'>caption task words wrap across several lines and use the entire list item width</li></ul><pre><code>caption code\nlonger caption code</code></pre></caption><tr><td><p>first paragraph</p><p>second paragraph</p><ol><li>list item</li></ol><pre><code>let cell = 1;\nnext line</code></pre><blockquote><p>linked paragraph<a href='https://example.com'>safe link</a><img src='./cell.png' width='80' height='40'></p></blockquote><table><tr><td>nested table</td></tr></table></td><td>neighbor</td></tr></table>";
    const CELL_IMAGE_SIZE: egui::Vec2 = egui::vec2(80.0, 40.0);
    const CAPTION_CODES: &str = "first captionsecond codestyled plain";
    const CODE_PADDING: f32 = 4.0;
    let mut fixture = fixture_with_view_state(
        "--native-inlay-hints",
        false,
        |_, _, _| true,
        None,
        "original rust",
    );
    let path = PathBuf::from(&fixture.path).with_file_name("cell-blocks.md");
    let image = path.with_file_name("cell.png");
    let mut png = png::Encoder::new(
        std::fs::File::create(&image).unwrap(),
        IMAGE_SIZE[0],
        IMAGE_SIZE[1],
    );
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    png.write_header()
        .unwrap()
        .write_image_data(IMAGE_PIXELS)
        .unwrap();
    let image_bytes = std::fs::read(&image).unwrap();
    std::fs::write(&path, CONTENT).unwrap();
    let path = path.to_str().unwrap().to_owned();
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: fixture.project.clone(),
            pane: None,
            path: path.clone(),
            preview: false,
        }
    )));
    wait(
        application,
        context,
        "table blocks live view",
        |application| {
            application.files.get(&path).is_some_and(|document| {
                application
                    .store
                    .views()
                    .for_document(document.id)
                    .next()
                    .is_some()
            })
        },
    );
    let document = application.files[&path].id;
    let key = application
        .store
        .views()
        .for_document(document)
        .next()
        .unwrap()
        .key
        .clone();
    paint(application, context, Vec::new());
    toggle_preview(application, context, &key.pane);
    wait(
        application,
        context,
        "table block image visible",
        |application| {
            application
                .editor_state
                .editor_markdown
                .image_rects(context.viewport_id(), &key.pane)
                .len()
                == 2
        },
    );
    let output = paint(application, context, Vec::new());
    let caption_codes = output
        .shapes
        .iter()
        .find_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.job.text == CAPTION_CODES => Some(
                text.galley
                    .job
                    .sections
                    .iter()
                    .map(|section| section.leading_space)
                    .collect::<Vec<_>>(),
            ),
            _ => None,
        })
        .expect("the caption codes");
    assert_eq!(
        caption_codes,
        [CODE_PADDING, 2.0 * CODE_PADDING, 2.0 * CODE_PADDING, 0.0],
        "each code element keeps its own padding"
    );
    for label in [
        CAPTION_CODES,
        "second caption",
        "9883.",
        "caption list item",
        "caption task words wrap across several lines and use the entire list item width",
        "caption code\nlonger caption code",
        "first paragraph",
        "second paragraph",
        "1.",
        "list item",
        "let cell = 1;\nnext line",
        "neighbor",
    ] {
        assert!(
            preview_text_contains(application, context, &key.pane, &output, label),
            "missing table block {label}"
        );
    }
    let images = application
        .editor_state
        .editor_markdown
        .image_rects(context.viewport_id(), &key.pane);
    assert_eq!(images.len(), 2);
    assert_eq!(images[1].size(), CELL_IMAGE_SIZE);
    assert_eq!(images[0].size(), CELL_IMAGE_SIZE);
    let position = application
        .editor_state
        .editor_markdown
        .geometry(context.viewport_id(), &key.pane)
        .2
        .unwrap()
        .center();
    scroll_at(application, context, position);
    let output = paint(application, context, Vec::new());
    assert!(preview_text_contains(
        application,
        context,
        &key.pane,
        &output,
        "nested table"
    ));
    assert_eq!(std::fs::read(&image).unwrap(), image_bytes);
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        CONTENT
    );
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::CloseTab {
            tab: key.tab,
            discard: false
        }
    )));
    wait(application, context, "table blocks closed", |application| {
        !application.files.contains_key(&path)
    });
    assert_eq!(std::fs::read_to_string(&path).unwrap(), CONTENT);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_markdown_토글은_편집기_식별자와_입력_undo_최신_본문을_보존한다() {
    let mut fixture = fixture_with_view_state(
        "--native-inlay-hints",
        false,
        |_, _, _| true,
        None,
        "original rust",
    );
    let path = PathBuf::from(&fixture.path).with_file_name("preview.md");
    let image = path.with_file_name("diagram.png");
    let mut png = png::Encoder::new(
        std::fs::File::create(&image).unwrap(),
        IMAGE_SIZE[0],
        IMAGE_SIZE[1],
    );
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    png.write_header()
        .unwrap()
        .write_image_data(IMAGE_PIXELS)
        .unwrap();
    std::fs::write(&path, ORIGINAL).unwrap();
    let path = path.to_str().unwrap().to_owned();
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: fixture.project.clone(),
            pane: None,
            path: path.clone(),
            preview: false,
        }
    )));
    wait(application, context, "markdown live view", |application| {
        application.files.get(&path).is_some_and(|document| {
            application
                .store
                .views()
                .for_document(document.id)
                .next()
                .is_some()
        })
    });
    let document = application.files[&path].id;
    let view = application
        .store
        .views()
        .for_document(document)
        .next()
        .unwrap();
    let tab = view.key.tab.clone();
    let pane = view.key.pane.clone();
    let view = view.id;
    let body = crate::editor_context_menu::body(context, view).unwrap();
    let before = application
        .store
        .views()
        .get(view)
        .unwrap()
        .selection
        .clone();
    {
        let mut settings = application.services.state.settings.write();
        settings.editor_font_size = CHANGED_EDITOR_FONT_SIZE;
        settings.theme_id = CHANGED_THEME.into();
    }
    application
        .settings_state
        .presentation_changes
        .record(&AppEvent::ThemeChanged {
            theme_id: CHANGED_THEME.into(),
        });
    wait(
        application,
        context,
        "markdown theme and editor font changed",
        |application| {
            application.settings_state.resolved_theme.id == CHANGED_THEME
                && application.editor.appearance.font.size == CHANGED_EDITOR_FONT_SIZE as f32
        },
    );
    assert_eq!(
        application.editor_state.editor_markdown_colors,
        taide_native_ui::presentation::editor_markdown_colors(
            &application.settings_state.resolved_theme
        )
        .unwrap()
    );
    paint(application, context, Vec::new());
    assert!(
        application
            .editor_state
            .editor_markdown
            .geometry(context.viewport_id(), &pane)
            .0
            .is_positive()
    );
    let position = application
        .editor_state
        .editor_markdown
        .geometry(context.viewport_id(), &pane)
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
    let output = paint(application, context, Vec::new());
    assert!(
        application
            .editor_state
            .editor_markdown
            .geometry(context.viewport_id(), &pane)
            .2
            .is_some()
    );
    assert!(text_contains(&output, "Markdown heading"));
    let preview_rect = application
        .editor_state
        .editor_markdown
        .geometry(context.viewport_id(), &pane)
        .2
        .unwrap();
    assert!(output.shapes.iter().any(|shape| matches!(&shape.shape, egui::Shape::Text(text) if text.pos.x >= preview_rect.left() && shape.clip_rect.intersects(preview_rect) && text.galley.job.text == "Markdown heading" && text.galley.job.sections.iter().all(|section| section.format.font_id.size == PREVIEW_HEADING_SIZE && section.format.color == application.editor_state.editor_markdown_colors.foreground))));
    assert!(preview_text_contains(
        application,
        context,
        &pane,
        &output,
        "HTML preview heading"
    ));
    for number in ["AA.", "-1.", "0.", "C.", "-4.", "-5."] {
        assert!(preview_text_contains(
            application,
            context,
            &pane,
            &output,
            number
        ));
    }
    wait(
        application,
        context,
        "relative image loaded",
        |application| {
            !application
                .editor_state
                .editor_markdown
                .image_rects(context.viewport_id(), &pane)
                .is_empty()
        },
    );
    let preview = application
        .editor_state
        .editor_markdown
        .geometry(context.viewport_id(), &pane)
        .2
        .unwrap();
    let image = application
        .editor_state
        .editor_markdown
        .image_rects(context.viewport_id(), &pane)[0];
    assert!(
        application
            .editor_state
            .editor_markdown
            .image_rects(context.viewport_id(), &pane)
            .len()
            > 1
    );
    assert!(image.width() <= preview.width());
    assert!(image.width() > 0.0);
    assert!(
        (image.width() / image.height() - IMAGE_SIZE[0] as f32 / IMAGE_SIZE[1] as f32).abs()
            < f32::EPSILON
    );
    assert_eq!(body_view(application, &path, &tab), view);
    let preview_scroll = application
        .editor_state
        .editor_markdown
        .scroll(context.viewport_id(), &pane)
        .1;
    scroll_at(application, context, preview_scroll.center());
    let output = paint(application, context, Vec::new());
    for label in ["Spanning caption", "group head", "footer data", "tall data"] {
        assert!(
            preview_text_contains(application, context, &pane, &output, label),
            "preview label: {label}"
        );
    }
    assert_eq!(
        crate::editor_context_menu::body(context, view).unwrap(),
        body
    );
    assert_eq!(
        application.store.views().get(view).unwrap().selection,
        before
    );
    let snapshot = application.store.documents().snapshot(document).unwrap();
    let end = snapshot.rope.len_bytes();
    application
        .store
        .set_view_state(
            view,
            taide_native_editor::view::SelectionSet {
                primary: 0,
                selections: vec![taide_native_editor::view::Selection {
                    anchor: 0,
                    head: end,
                }],
            },
            taide_native_editor::view::ScrollPosition::default(),
            Vec::new(),
        )
        .unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    let excessive = format!(
        "{}safe{}",
        "<div>".repeat(EXCESSIVE_NESTING),
        "</div>".repeat(EXCESSIVE_NESTING)
    );
    paint(
        application,
        context,
        vec![egui::Event::Paste(excessive.clone())],
    );
    application
        .editor_state
        .editor_markdown
        .expire_update(context.viewport_id(), &pane);
    let output = paint(application, context, Vec::new());
    assert!(preview_text_contains(
        application,
        context,
        &pane,
        &output,
        &presentation::message(&application.locale, "editor.markdownPreviewError", &[])
    ));
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        excessive
    );
    context.memory_mut(|memory| memory.request_focus(body));
    paint(
        application,
        context,
        key(
            egui::Key::Z,
            egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND,
        ),
    );
    application
        .editor_state
        .editor_markdown
        .expire_update(context.viewport_id(), &pane);
    let output = paint(application, context, Vec::new());
    assert!(preview_text_contains(
        application,
        context,
        &pane,
        &output,
        "HTML preview heading"
    ));
    assert!(!preview_text_contains(
        application,
        context,
        &pane,
        &output,
        &presentation::message(&application.locale, "editor.markdownPreviewError", &[])
    ));
    context.memory_mut(|memory| memory.request_focus(body));
    paint(
        application,
        context,
        vec![egui::Event::Paste(UPDATED.into())],
    );
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        UPDATED
    );
    application
        .editor_state
        .editor_markdown
        .expire_update(context.viewport_id(), &pane);
    let output = paint(application, context, Vec::new());
    assert!(text_contains(&output, "Updated heading"));
    assert!(!text_contains(&output, "Markdown heading"));
    context.memory_mut(|memory| memory.request_focus(body));
    paint(
        application,
        context,
        key(
            egui::Key::Z,
            egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND,
        ),
    );
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        ORIGINAL
    );
    application
        .editor_state
        .editor_markdown
        .expire_update(context.viewport_id(), &pane);
    let output = paint(application, context, Vec::new());
    assert!(text_contains(&output, "Markdown heading"));
    assert!(!text_contains(&output, "Updated heading"));
    let other = PathBuf::from(&path).with_file_name("other.md");
    std::fs::write(&other, "# Other heading").unwrap();
    let other = other.to_str().unwrap().to_owned();
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: fixture.project.clone(),
            pane: Some(pane.clone()),
            path: other.clone(),
            preview: false,
        }
    )));
    wait(
        application,
        context,
        "other markdown live view",
        |application| {
            application.files.get(&other).is_some_and(|document| {
                application
                    .store
                    .views()
                    .for_document(document.id)
                    .next()
                    .is_some()
            })
        },
    );
    let other_tab = application
        .store
        .views()
        .for_document(application.files[&other].id)
        .next()
        .unwrap()
        .key
        .tab
        .clone();
    let output = paint(application, context, Vec::new());
    assert!(text_contains(&output, "Other heading"));
    assert!(!text_contains(&output, "Markdown heading"));
    assert!(
        application
            .editor_state
            .editor_markdown
            .geometry(context.viewport_id(), &pane)
            .2
            .is_some()
    );
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::CloseTab {
            tab: other_tab,
            discard: false
        }
    )));
    wait(
        application,
        context,
        "other markdown closed",
        |application| !application.files.contains_key(&other),
    );
    let output = paint(application, context, Vec::new());
    assert!(text_contains(&output, "Markdown heading"));
    application.request_tab_close(tab.clone());
    application
        .editor_state
        .pending_tab_close
        .as_mut()
        .unwrap()
        .automatic_choice = Some(crate::close_dialog::CloseChoice::Discard);
    wait(
        application,
        context,
        "preview source closed",
        |application| !application.files.contains_key(&path),
    );
    assert!(
        application
            .editor_state
            .editor_markdown
            .geometry(context.viewport_id(), &pane)
            .2
            .is_none()
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), ORIGINAL);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

fn render_later_pane_edit(
    application: &mut NativeApplication,
    context: &egui::Context,
    earlier: &PaneId,
    edited: &PaneId,
) -> egui::FullOutput {
    let viewport = context.viewport_id();
    application
        .editor_state
        .editor_markdown
        .expire_update(viewport, edited);
    paint(application, context, Vec::new());
    application
        .editor_state
        .editor_markdown
        .expire_update(viewport, earlier);
    paint(application, context, Vec::new())
}

#[test]
fn 실제_markdown_두_뷰는_토글과_본문_미리보기_scroll을_분리하고_mirror_undo를_공유한다() {
    let text = (0..SCROLL_PARAGRAPHS)
        .map(|index| format!("Paragraph {index}\n\n"))
        .collect::<String>();
    let mut fixture = fixture_with_view_state(
        "--native-inlay-hints",
        false,
        |_, _, _| true,
        None,
        "original rust",
    );
    let path = PathBuf::from(&fixture.path).with_file_name("scroll.md");
    std::fs::write(&path, &text).unwrap();
    let path = path.to_str().unwrap().to_owned();
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: fixture.project.clone(),
            pane: None,
            path: path.clone(),
            preview: false,
        }
    )));
    wait(application, context, "markdown main view", |application| {
        application.files.get(&path).is_some_and(|document| {
            application
                .store
                .views()
                .for_document(document.id)
                .next()
                .is_some()
        })
    });
    let document = application.files[&path].id;
    let main = application
        .store
        .views()
        .for_document(document)
        .next()
        .unwrap()
        .clone();
    let main_body = crate::editor_context_menu::body(context, main.id).unwrap();
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileToSide(
            taide_model::layout::OpenTabInSplitRequest {
                project_id: fixture.project.clone(),
                target_pane: main.key.pane.clone(),
                edge: taide_model::layout::DropEdge::Right,
                kind: TabKind::File { path: path.clone() },
                title: "scroll.md".into(),
                preview: false,
            },
        )
    )));
    wait(
        application,
        context,
        "markdown mirror view",
        |application| application.store.views().for_document(document).count() > 1,
    );
    let mirror = application
        .store
        .views()
        .for_document(document)
        .find(|view| view.id != main.id)
        .unwrap()
        .clone();
    toggle_preview(application, context, &main.key.pane);
    assert!(
        application
            .editor_state
            .editor_markdown
            .geometry(context.viewport_id(), &mirror.key.pane)
            .2
            .is_none()
    );
    toggle_preview(application, context, &mirror.key.pane);
    assert_eq!(
        crate::editor_context_menu::body(context, main.id).unwrap(),
        main_body
    );
    context.memory_mut(|memory| memory.request_focus(main_body));
    paint(
        application,
        context,
        key(egui::Key::ArrowRight, egui::Modifiers::NONE),
    );
    assert_eq!(
        application
            .store
            .views()
            .get(main.id)
            .unwrap()
            .selection
            .selections[0]
            .head,
        1
    );
    assert_eq!(
        application
            .store
            .views()
            .get(mirror.id)
            .unwrap()
            .selection
            .selections[0]
            .head,
        0
    );
    let main_before = application.store.views().get(main.id).unwrap().clone();
    let mirror_before = application.store.views().get(mirror.id).unwrap().clone();
    let preview = application
        .editor_state
        .editor_markdown
        .scroll(context.viewport_id(), &main.key.pane)
        .1;
    scroll_at(application, context, preview.center());
    let preview_offset = application
        .editor_state
        .editor_markdown
        .scroll(context.viewport_id(), &main.key.pane)
        .0;
    assert!(preview_offset.y > 0.0);
    assert_eq!(
        application
            .editor_state
            .editor_markdown
            .scroll(context.viewport_id(), &mirror.key.pane)
            .0,
        egui::Vec2::ZERO
    );
    assert_eq!(
        application.store.views().get(main.id).unwrap().scroll,
        main_before.scroll
    );
    assert_eq!(
        application.store.views().get(mirror.id).unwrap().scroll,
        mirror_before.scroll
    );
    let editor = application
        .editor_state
        .editor_markdown
        .geometry(context.viewport_id(), &main.key.pane)
        .1;
    scroll_at(application, context, editor.center());
    assert!(application.store.views().get(main.id).unwrap().scroll.y > main_before.scroll.y);
    assert_eq!(
        application
            .editor_state
            .editor_markdown
            .scroll(context.viewport_id(), &main.key.pane)
            .0,
        preview_offset
    );
    assert_eq!(
        application.store.views().get(mirror.id).unwrap().scroll,
        mirror_before.scroll
    );
    let mirror_body = crate::editor_context_menu::body(context, mirror.id).unwrap();
    context.memory_mut(|memory| memory.request_focus(mirror_body));
    paint(
        application,
        context,
        vec![egui::Event::Paste("# Mirror update\n\n".into())],
    );
    let output = render_later_pane_edit(application, context, &main.key.pane, &mirror.key.pane);
    assert!(preview_text_contains(
        application,
        context,
        &mirror.key.pane,
        &output,
        "Mirror update"
    ));
    assert!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string()
            .starts_with("# Mirror update")
    );
    assert_eq!(
        application
            .store
            .views()
            .get(main.id)
            .unwrap()
            .selection
            .selections[0]
            .head,
        "# Mirror update\n\n".len() + 1
    );
    context.memory_mut(|memory| memory.request_focus(mirror_body));
    paint(
        application,
        context,
        key(
            egui::Key::Z,
            egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND,
        ),
    );
    render_later_pane_edit(application, context, &main.key.pane, &mirror.key.pane);
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        text
    );
    toggle_preview(application, context, &main.key.pane);
    assert!(
        application
            .editor_state
            .editor_markdown
            .geometry(context.viewport_id(), &main.key.pane)
            .2
            .is_none()
    );
    assert!(
        application
            .editor_state
            .editor_markdown
            .geometry(context.viewport_id(), &mirror.key.pane)
            .2
            .is_some()
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    application.request_tab_close(mirror.key.tab.clone());
    if let Some(pending) = &mut application.editor_state.pending_tab_close {
        pending.automatic_choice = Some(crate::close_dialog::CloseChoice::Discard);
    }
    wait(
        application,
        context,
        "markdown mirror closed",
        |application| application.store.views().get(mirror.id).is_none(),
    );
    assert_eq!(
        application.store.views().get(main.id).unwrap().document,
        document
    );
    assert_eq!(application.files[&path].id, document);
    application.request_tab_close(main.key.tab.clone());
    if let Some(pending) = &mut application.editor_state.pending_tab_close {
        pending.automatic_choice = Some(crate::close_dialog::CloseChoice::Discard);
    }
    wait(
        application,
        context,
        "markdown main closed",
        |application| !application.files.contains_key(&path),
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), text);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_markdown_lossy_readonly는_미리보기_scroll과_선택을_허용하고_입력을_거절한다() {
    let text = (0..SCROLL_PARAGRAPHS)
        .map(|index| format!("Readonly paragraph {index}\n\n"))
        .collect::<String>();
    let bytes = [text.as_bytes(), &[INVALID_UTF8]].concat();
    let mut fixture = fixture_with_view_state(
        "--native-inlay-hints",
        false,
        |_, _, _| true,
        None,
        "original rust",
    );
    let path = PathBuf::from(&fixture.path).with_file_name("readonly.md");
    std::fs::write(&path, &bytes).unwrap();
    let path = path.to_str().unwrap().to_owned();
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: fixture.project.clone(),
            pane: None,
            path: path.clone(),
            preview: false,
        }
    )));
    wait(
        application,
        context,
        "readonly markdown view",
        |application| {
            application.files.get(&path).is_some_and(|document| {
                application
                    .store
                    .views()
                    .for_document(document.id)
                    .next()
                    .is_some()
            })
        },
    );
    let document = application.files[&path].id;
    let view = application
        .store
        .views()
        .for_document(document)
        .next()
        .unwrap()
        .clone();
    let before = application.store.documents().snapshot(document).unwrap();
    assert!(before.metadata.read_only && before.metadata.lossy);
    toggle_preview(application, context, &view.key.pane);
    let output = paint(application, context, Vec::new());
    assert!(preview_text_contains(
        application,
        context,
        &view.key.pane,
        &output,
        "Readonly paragraph 0"
    ));
    let body = crate::editor_context_menu::body(context, view.id).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    paint(
        application,
        context,
        key(egui::Key::ArrowRight, egui::Modifiers::NONE),
    );
    assert_eq!(
        application
            .store
            .views()
            .get(view.id)
            .unwrap()
            .selection
            .selections[0]
            .head,
        1
    );
    paint(
        application,
        context,
        vec![
            egui::Event::Paste("changed".into()),
            egui::Event::Text("changed".into()),
        ],
    );
    let preview = application
        .editor_state
        .editor_markdown
        .scroll(context.viewport_id(), &view.key.pane)
        .1;
    let editor_before = application
        .store
        .views()
        .get(view.id)
        .unwrap()
        .scroll
        .clone();
    scroll_at(application, context, preview.center());
    assert!(
        application
            .editor_state
            .editor_markdown
            .scroll(context.viewport_id(), &view.key.pane)
            .0
            .y
            > 0.0
    );
    assert_eq!(
        application.store.views().get(view.id).unwrap().scroll,
        editor_before
    );
    let output = paint(application, context, Vec::new());
    let tracks = taide_native_ui::ui_scroll::inspection_tracks(context, &output.shapes);
    const TOLERANCE: f32 = 0.5;
    let close = |left: f32, right: f32| (left - right).abs() < TOLERANCE;
    assert!(
        tracks.iter().any(|(track, _)| {
            close(track.width(), taide_native_ui::ui_scroll::TRACK_SIZE)
                && close(track.right(), preview.right())
                && close(track.top(), preview.top())
                && close(
                    track.bottom(),
                    preview.bottom() - taide_native_ui::ui_scroll::TRACK_SIZE,
                )
        }),
        "vertical overlay track stops 10px above the bottom: {tracks:?} {preview:?}"
    );
    let after = application.store.documents().snapshot(document).unwrap();
    assert_eq!(after.revision, before.revision);
    assert_eq!(after.rope.to_string(), before.rope.to_string());
    assert_eq!(after.dirty, before.dirty);
    assert!(after.metadata.read_only && after.metadata.lossy);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::CloseTab {
            tab: view.key.tab.clone(),
            discard: false
        }
    )));
    wait(
        application,
        context,
        "readonly markdown closed",
        |application| !application.files.contains_key(&path),
    );
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_markdown_중첩_code_raw_input_details는_원본_상자와_접힘을_그리고_입력하면_open_속성으로_돌아간다()
 {
    const CONTENT: &str = "intro\n\n<p><code>outer <code>inner</code> tail</code> <input type='text' value='typed'></p>\n\n<details><summary>Sum line</summary>\n\nBody text\n\n</details>\n";
    const TYPED: &str = "x";
    let mut fixture = fixture_with_view_state(
        "--native-inlay-hints",
        false,
        |_, _, _| true,
        None,
        "original rust",
    );
    let path = PathBuf::from(&fixture.path).with_file_name("details.md");
    std::fs::write(&path, CONTENT).unwrap();
    let path = path.to_str().unwrap().to_owned();
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: fixture.project.clone(),
            pane: None,
            path: path.clone(),
            preview: false,
        }
    )));
    wait(application, context, "details live view", |application| {
        application.files.get(&path).is_some_and(|document| {
            application
                .store
                .views()
                .for_document(document.id)
                .next()
                .is_some()
        })
    });
    let document = application.files[&path].id;
    let view = application
        .store
        .views()
        .for_document(document)
        .next()
        .unwrap()
        .clone();
    let pane = view.key.pane.clone();
    paint(application, context, Vec::new());
    toggle_preview(application, context, &pane);
    let output = paint(application, context, Vec::new());
    let preview = application
        .editor_state
        .editor_markdown
        .geometry(context.viewport_id(), &pane)
        .2
        .unwrap();
    let text_rect = |output: &egui::FullOutput, label: &str| {
        output.shapes.iter().find_map(|shape| match &shape.shape {
            egui::Shape::Text(text)
                if text.galley.job.text == label && text.pos.x >= preview.left() =>
            {
                Some(
                    text.galley
                        .rows
                        .iter()
                        .fold(egui::Rect::NOTHING, |rect, row| {
                            rect.union(row.rect_without_leading_space())
                        })
                        .translate(text.pos.to_vec2()),
                )
            }
            _ => None,
        })
    };
    let boxes = |output: &egui::FullOutput, label: &str| {
        fn collect(shape: &egui::Shape, rects: &mut Vec<egui::Rect>) {
            match shape {
                egui::Shape::Rect(rect) if rect.fill.a() > 0 => rects.push(rect.rect),
                egui::Shape::Vec(shapes) => {
                    for shape in shapes {
                        collect(shape, rects)
                    }
                }
                _ => {}
            }
        }
        let center = text_rect(output, label).unwrap().center();
        let mut rects = Vec::new();
        for shape in &output.shapes {
            collect(&shape.shape, &mut rects);
        }
        rects
            .into_iter()
            .filter(|rect| rect.contains(center) && rect.width() < preview.width())
            .count()
    };
    assert_eq!(boxes(&output, "inner"), 2);
    assert_eq!(boxes(&output, "outer "), 1);
    assert_eq!(boxes(&output, "typed"), 0);
    assert!(preview_text_contains(
        application,
        context,
        &pane,
        &output,
        "Sum line"
    ));
    assert!(!preview_text_contains(
        application,
        context,
        &pane,
        &output,
        "Body text"
    ));
    let summary = text_rect(&output, "Sum line").unwrap().center();
    for pressed in [true, false] {
        paint(
            application,
            context,
            vec![
                egui::Event::PointerMoved(summary),
                egui::Event::PointerButton {
                    pos: summary,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    }
    let output = paint(application, context, Vec::new());
    assert!(preview_text_contains(
        application,
        context,
        &pane,
        &output,
        "Body text"
    ));
    let output = paint(application, context, Vec::new());
    assert!(preview_text_contains(
        application,
        context,
        &pane,
        &output,
        "Body text"
    ));
    let body = crate::editor_context_menu::body(context, view.id).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    paint(application, context, vec![egui::Event::Text(TYPED.into())]);
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        format!("{TYPED}{CONTENT}")
    );
    application
        .editor_state
        .editor_markdown
        .expire_update(context.viewport_id(), &pane);
    let output = paint(application, context, Vec::new());
    assert!(preview_text_contains(
        application,
        context,
        &pane,
        &output,
        &format!("{TYPED}intro")
    ));
    assert!(!preview_text_contains(
        application,
        context,
        &pane,
        &output,
        "Body text"
    ));
    context.memory_mut(|memory| memory.request_focus(body));
    paint(
        application,
        context,
        key(
            egui::Key::Z,
            egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND,
        ),
    );
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string(),
        CONTENT
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), CONTENT);
    application
        .editor_state
        .editor_markdown
        .expire_update(context.viewport_id(), &pane);
    let output = paint(application, context, Vec::new());
    assert!(preview_text_contains(
        application,
        context,
        &pane,
        &output,
        "intro"
    ));
    assert!(
        !preview_text_contains(application, context, &pane, &output, "Body text"),
        "undo back to the expanded content keeps the open attribute"
    );
    paint(
        application,
        context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    assert_ne!(
        context.layer_id_at(summary).map(|layer| layer.order),
        Some(egui::Order::Tooltip),
        "the completion list from typing no longer covers the summary"
    );
    for pressed in [true, false] {
        paint(
            application,
            context,
            vec![
                egui::Event::PointerMoved(summary),
                egui::Event::PointerButton {
                    pos: summary,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    }
    let output = paint(application, context, Vec::new());
    assert!(preview_text_contains(
        application,
        context,
        &pane,
        &output,
        "Body text"
    ));
    toggle_preview(application, context, &pane);
    toggle_preview(application, context, &pane);
    let output = paint(application, context, Vec::new());
    assert!(preview_text_contains(
        application,
        context,
        &pane,
        &output,
        "Sum line"
    ));
    assert!(
        !preview_text_contains(application, context, &pane, &output, "Body text"),
        "reopening the preview keeps the open attribute"
    );
    application.request_tab_close(view.key.tab.clone());
    application
        .editor_state
        .pending_tab_close
        .as_mut()
        .unwrap()
        .automatic_choice = Some(crate::close_dialog::CloseChoice::Discard);
    wait(application, context, "details closed", |application| {
        !application.files.contains_key(&path)
    });
    assert_eq!(std::fs::read_to_string(&path).unwrap(), CONTENT);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

fn open_align_preview(fixture: &mut Fixture, content: &str) -> PaneId {
    let path = PathBuf::from(&fixture.path).with_file_name("align.md");
    let mut png = png::Encoder::new(
        std::fs::File::create(path.with_file_name("badge.png")).unwrap(),
        IMAGE_SIZE[0],
        IMAGE_SIZE[1],
    );
    png.set_color(png::ColorType::Rgba);
    png.set_depth(png::BitDepth::Eight);
    png.write_header()
        .unwrap()
        .write_image_data(IMAGE_PIXELS)
        .unwrap();
    std::fs::write(&path, content).unwrap();
    let path = path.to_str().unwrap().to_owned();
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: fixture.project.clone(),
            pane: None,
            path: path.clone(),
            preview: false,
        }
    )));
    wait(application, context, "align live view", |application| {
        application.files.get(&path).is_some_and(|document| {
            application
                .store
                .views()
                .for_document(document.id)
                .next()
                .is_some()
        })
    });
    let document = application.files[&path].id;
    let pane = application
        .store
        .views()
        .for_document(document)
        .next()
        .unwrap()
        .key
        .pane
        .clone();
    paint(application, context, Vec::new());
    toggle_preview(application, context, &pane);
    pane
}

fn show_markdown(fixture: &mut Fixture, name: &str) -> (DocumentId, PaneId) {
    let path = PathBuf::from(&fixture.path)
        .with_file_name(name)
        .to_str()
        .unwrap()
        .to_owned();
    let application = fixture.application.as_mut().unwrap();
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::OpenFileTab {
            project: fixture.project.clone(),
            pane: None,
            path: path.clone(),
            preview: false,
        }
    )));
    let shown = |application: &NativeApplication| {
        let document = application.files.get(&path)?.id;
        let layouts = application.services.state.layouts.read();
        let layout = &layouts[&fixture.project];
        let pane = layout.focused_pane.clone();
        let tab = &taide_native_ui::snapshot::active_tab(&layout.root, &pane)?.id;
        application
            .store
            .views()
            .for_document(document)
            .any(|view| view.key.pane == pane && view.key.tab == *tab)
            .then_some((document, pane))
    };
    wait(application, &fixture.context, name, |application| {
        shown(application).is_some()
    });
    for _ in 0..SETTLE_FRAMES {
        paint(application, &fixture.context, Vec::new());
    }
    shown(application).unwrap()
}

#[test]
fn 실제_markdown_미리보기는_처음_여는_문서를_맨_위에서_시작하고_본_문서는_보던_자리로_돌아간다() {
    const NAMES: [&str; 2] = ["first.md", "second.md"];
    let mut fixture = fixture_with_view_state(
        "--native-inlay-hints",
        false,
        |_, _, _| true,
        None,
        "original rust",
    );
    for name in NAMES {
        std::fs::write(
            PathBuf::from(&fixture.path).with_file_name(name),
            format!("# {name}\n\n{}", "paragraph\n\n".repeat(SCROLL_PARAGRAPHS)),
        )
        .unwrap();
    }
    let offset = |fixture: &Fixture, pane: &PaneId| {
        let application = fixture.application.as_ref().unwrap();
        application
            .editor_state
            .editor_markdown
            .scroll(fixture.context.viewport_id(), pane)
            .0
            .y
    };
    let scroll = |fixture: &mut Fixture, pane: &PaneId| {
        let application = fixture.application.as_mut().unwrap();
        let preview = application
            .editor_state
            .editor_markdown
            .geometry(fixture.context.viewport_id(), pane)
            .2
            .unwrap();
        scroll_at(application, &fixture.context, preview.center());
    };
    let (first, pane) = show_markdown(&mut fixture, NAMES[0]);
    let context = fixture.context.clone();
    toggle_preview(fixture.application.as_mut().unwrap(), &context, &pane);
    assert_eq!(offset(&fixture, &pane), 0.0);
    scroll(&mut fixture, &pane);
    scroll(&mut fixture, &pane);
    let first_offset = offset(&fixture, &pane);
    assert!(first_offset > 0.0);

    let (second, second_pane) = show_markdown(&mut fixture, NAMES[1]);
    assert_ne!(first, second);
    assert_eq!(pane, second_pane);
    assert_eq!(offset(&fixture, &pane), 0.0, "처음 여는 문서");
    scroll(&mut fixture, &pane);
    let second_offset = offset(&fixture, &pane);
    assert!(second_offset > 0.0 && second_offset < first_offset);

    assert_eq!(show_markdown(&mut fixture, NAMES[0]).0, first);
    assert_eq!(offset(&fixture, &pane), first_offset, "앞서 본 문서");
    assert_eq!(show_markdown(&mut fixture, NAMES[1]).0, second);
    assert_eq!(offset(&fixture, &pane), second_offset);

    toggle_preview(fixture.application.as_mut().unwrap(), &context, &pane);
    toggle_preview(fixture.application.as_mut().unwrap(), &context, &pane);
    assert_eq!(offset(&fixture, &pane), second_offset, "껐다 켠 문서");
}

#[test]
fn 실제_markdown_미리보기의_글이_없는_목록_항목은_번호와_점과_체크_상자마다_한_줄을_차지한다() {
    const LINE_HEIGHT: f32 = 20.0;
    const CONTENT: &str = "1. one\n2.\n3. three\n\n## bullets\n\n- alpha\n-\n- gamma\n\n## tasks\n\n- [ ] todo\n- [ ] \n- [x] done\n\n## open\n\n- last\n- ";
    let mut fixture = fixture_with_view_state(
        "--native-inlay-hints",
        false,
        |_, _, _| true,
        None,
        "original rust",
    );
    let pane = open_align_preview(&mut fixture, CONTENT);
    let context = fixture.context.clone();
    let application = fixture.application.as_mut().unwrap();
    let output = paint(application, &context, Vec::new());
    let preview = application
        .editor_state
        .editor_markdown
        .geometry(context.viewport_id(), &pane)
        .2
        .unwrap();
    let top = |label: &str| {
        output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text)
                    if text.galley.job.text == label && text.pos.x >= preview.left() =>
                {
                    Some(text.pos.y)
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("{label} 를 그리지 않았습니다"))
    };
    for (above, below) in [("one", "three"), ("alpha", "gamma"), ("todo", "done")] {
        assert_eq!(top(below) - top(above), LINE_HEIGHT * 2.0, "{above}");
    }
    assert_eq!(top("2.") - top("1."), LINE_HEIGHT);
    assert_eq!(top("3.") - top("2."), LINE_HEIGHT);
}

#[test]
fn 실제_markdown_미리보기는_html_align을_제목_문단_div와_그_안의_그림에_적용하고_안쪽_align이_이긴다()
 {
    const CONTENT: &str = "<h1 align=\"center\">heading center</h1>\n\n<h2 align=\"RIGHT\">heading right</h2>\n\n<p align=\"center\">\n  paragraph center\n</p>\n\n<p align=\"right\">paragraph right</p>\n\n<p align=\"center\">\n  <img src=\"./badge.png\" width=\"80\" height=\"40\" alt=\"logo\">\n</p>\n\n<p align=\"right\"><a href=\"https://example.com\"><img src=\"./badge.png\" width=\"80\" height=\"40\" alt=\"badge\"></a></p>\n\n<div align=\"center\">\n\n### nested heading\n\n**bold** center [link](./other.md)\n\n![inside](./badge.png)\n\n<p align=\"left\">inner left</p>\n\n<div align=\"right\">inner right</div>\n\n</div>\n\n<center>center tag</center>\n\nplain paragraph\n";
    const IMAGE_WIDTH: f32 = 80.0;
    const TOLERANCE: f32 = 1.0;
    let mut fixture = fixture_with_view_state(
        "--native-inlay-hints",
        false,
        |_, _, _| true,
        None,
        "original rust",
    );
    let pane = open_align_preview(&mut fixture, CONTENT);
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    wait(application, context, "badges loaded", |application| {
        application
            .editor_state
            .editor_markdown
            .image_rects(context.viewport_id(), &pane)
            .len()
            == 3
    });
    let output = paint(application, context, Vec::new());
    let preview = application
        .editor_state
        .editor_markdown
        .geometry(context.viewport_id(), &pane)
        .2
        .unwrap();
    let glyphs = |label: &str| {
        output
            .shapes
            .iter()
            .find_map(|shape| match &shape.shape {
                egui::Shape::Text(text)
                    if text.galley.job.text.trim() == label && text.pos.x >= preview.left() =>
                {
                    let inked = text
                        .galley
                        .rows
                        .iter()
                        .flat_map(|row| {
                            row.glyphs
                                .iter()
                                .filter(|glyph| !glyph.chr.is_whitespace())
                                .map(|glyph| glyph.logical_rect().translate(row.pos.to_vec2()))
                        })
                        .fold(egui::Rect::NOTHING, egui::Rect::union);
                    Some(inked.translate(text.pos.to_vec2()))
                }
                _ => None,
            })
            .unwrap_or_else(|| panic!("{label} is not in the preview"))
    };
    let left = glyphs("plain paragraph").left();
    let right = glyphs("paragraph right").right();
    let middle = (left + right) / 2.0;
    assert!(
        right - left > preview.width() / 2.0 && preview.right() - right <= left - preview.left(),
        "{left}..{right} of {preview:?}"
    );
    let mut found = Vec::new();
    let mut check = |label: &str, actual: f32, wanted: f32| {
        if (actual - wanted).abs() > TOLERANCE {
            found.push(format!("{label}: {actual} instead of {wanted}"));
        }
    };
    for label in [
        "heading center",
        "paragraph center",
        "nested heading",
        "bold center link",
        "center tag",
    ] {
        check(label, glyphs(label).center().x, middle);
    }
    for label in ["heading right", "inner right"] {
        check(label, glyphs(label).right(), right);
    }
    check("inner left", glyphs("inner left").left(), left);
    let mut images = application
        .editor_state
        .editor_markdown
        .image_rects(context.viewport_id(), &pane)
        .to_vec();
    images.sort_by(|a, b| a.top().total_cmp(&b.top()));
    for image in &images[..2] {
        assert_eq!(image.width(), IMAGE_WIDTH);
    }
    check("logo", images[0].center().x, middle);
    check("badge", images[1].right(), right);
    check("inside", images[2].center().x, middle);
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn 실제_markdown_미리보기는_가운데와_오른쪽_정렬_안의_긴_명령을_첫_글자부터_보이고_코드가_든_문단을_줄마다_정렬한다()
 {
    const COMMAND: &str = "curl -fsSL https://example.com/taide/install.sh | sh -s -- --channel stable --prefix /usr/local --with-command-line-tool --with-shell-completions --yes --verbose";
    const CODE_PADDING: f32 = 12.0;
    const CODE_SIDE_PADDING: f32 = 4.0;
    const PARAGRAPH: &str = "Install the command line tool with <code>taide install</code> first, then open any folder with <code>taide open</code> and look at every changed file in the window that comes up, or read the guide.";
    for (align, factor) in [("center", 0.5), ("right", 1.0)] {
        let mut fixture = fixture_with_view_state(
            "--native-inlay-hints",
            false,
            |_, _, _| true,
            None,
            "original rust",
        );
        let content = format!(
            "above\n\n<div align=\"{align}\">\n\n```sh\n{COMMAND}\n```\n\n</div>\n\n<p align=\"{align}\">end mark</p>\n\n<p align=\"{align}\">{PARAGRAPH}</p>\n\nbelow\n"
        );
        let pane = open_align_preview(&mut fixture, &content);
        let application = fixture.application.as_mut().unwrap();
        let context = &fixture.context;
        let preview = |application: &NativeApplication| {
            application
                .editor_state
                .editor_markdown
                .geometry(context.viewport_id(), &pane)
                .2
        };
        wait(application, context, "aligned code", |application| {
            preview(application).is_some()
        });
        let left = preview(application).unwrap().left();
        let mut output = paint(application, context, Vec::new());
        for _ in 0..SETTLE_FRAMES {
            output = paint(application, context, Vec::new());
        }
        let texts = output
            .shapes
            .iter()
            .filter(|shape| shape.clip_rect.left() >= left)
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) => Some(text),
                _ => None,
            })
            .map(|text| {
                let glyphs = text
                    .galley
                    .rows
                    .iter()
                    .flat_map(|row| {
                        row.glyphs
                            .iter()
                            .filter(|glyph| !glyph.chr.is_whitespace())
                            .map(|glyph| {
                                glyph
                                    .logical_rect()
                                    .translate(text.pos.to_vec2() + row.pos.to_vec2())
                            })
                    })
                    .collect::<Vec<_>>();
                (text.galley.job.text.trim().to_owned(), glyphs)
            })
            .collect::<Vec<_>>();
        let bounds = |label: &str| {
            texts
                .iter()
                .find(|(text, _)| text == label)
                .unwrap_or_else(|| panic!("{label} is not in the preview"))
                .1
                .iter()
                .copied()
                .fold(egui::Rect::NOTHING, egui::Rect::union)
        };
        let (above, end, below) = (bounds("above"), bounds("end mark"), bounds("below"));
        let command = bounds(COMMAND).left();
        assert!(
            (command - above.left() - CODE_PADDING).abs() <= 1.0,
            "{align}: the command starts at {command}, the page at {}",
            above.left()
        );
        let mut lines: Vec<egui::Rect> = Vec::new();
        for glyph in texts
            .iter()
            .flat_map(|(_, glyphs)| glyphs)
            .filter(|glyph| (end.bottom()..below.top()).contains(&glyph.center().y))
        {
            match lines
                .iter_mut()
                .find(|line| line.y_range().contains(glyph.center().y))
            {
                Some(line) => *line = line.union(*glyph),
                None => lines.push(*glyph),
            }
        }
        assert!(lines.len() > 1, "{align}: {lines:?}");
        let anchor = |line: egui::Rect| line.left() + line.width() * factor;
        for line in lines {
            assert!(
                (anchor(line) - anchor(end)).abs() <= CODE_SIDE_PADDING,
                "{align}: {line:?} beside {end:?}"
            );
        }
    }
}
