use crate::application::auxiliary_window_tests::step_until;
use crate::application::explorer_search_tests::{ROW_CLICK_INSET, sidebar_node};
use crate::application::inlay_hints_tests::key;
use crate::application::project_rail_tests::{click_label, launch, node_rect, pointer, step};
use crate::application::search_panel_tests::{
    Launched, click, launch_project, message, project_state, role_rect, texts,
};
use crate::application::*;
use crate::open_with::{Mode, PreviewKind, Surface};

const HTML_FILE: &str = "page.html";
const HTML_TEXT: &str = "synthetic html text";
const NEEDLE: &str = "needle";
const NEEDLE_LINE: &str = "needle html line";
const SETTLE_FRAMES: usize = 8;

fn active_file(application: &NativeApplication, project: &ProjectId) -> Option<(String, bool)> {
    let layouts = application.services.state.layouts.read();
    let layout = &layouts[project];
    taide_native_ui::snapshot::active_tab(&layout.root, &layout.focused_pane).and_then(|tab| {
        match &tab.kind {
            TabKind::File { path } => Some((path.clone(), tab.preview)),
            _ => None,
        }
    })
}

fn active_tab_of(
    application: &NativeApplication,
    project: &ProjectId,
    path: &str,
) -> Option<TabId> {
    let layouts = application.services.state.layouts.read();
    let layout = &layouts[project];
    taide_native_ui::snapshot::active_tab(&layout.root, &layout.focused_pane)
        .filter(|tab| matches!(&tab.kind, TabKind::File { path: open } if open == path))
        .map(|tab| tab.id.clone())
}

fn file_tabs(application: &NativeApplication, project: &ProjectId, path: &str) -> usize {
    let layouts = application.services.state.layouts.read();
    crate::tabs::tabs_in(&layouts[project].root)
        .into_iter()
        .filter(|tab| matches!(&tab.kind, TabKind::File { path: open } if open == path))
        .count()
}

fn tab_bar() -> egui::Rect {
    egui::Rect::from_min_max(
        egui::Pos2::ZERO,
        egui::pos2(
            f32::INFINITY,
            taide_native_ui::shell::TITLE_HEIGHT + taide_native_ui::shell::TAB_HEIGHT,
        ),
    )
}

fn row_point(row: egui::Rect) -> egui::Pos2 {
    egui::pos2(row.left() + ROW_CLICK_INSET, row.center().y)
}

fn click_row(application: &mut NativeApplication, context: &egui::Context, name: &str) {
    let output = step_until(application, context, name, |_, output| {
        sidebar_node(output, name).is_some()
    });
    let row = sidebar_node(&output, name).unwrap();
    step(
        application,
        context,
        pointer(row_point(row), egui::PointerButton::Primary),
    );
}

fn submenu_rect(output: &egui::FullOutput, label: &str) -> Option<egui::Rect> {
    output
        .platform_output
        .accesskit_update
        .as_ref()?
        .nodes
        .iter()
        .filter(|(_, node)| node.label().is_some_and(|text| text.starts_with(label)))
        .find_map(|(_, node)| node.bounds())
        .map(|bounds| {
            egui::Rect::from_min_max(
                egui::pos2(bounds.x0 as f32, bounds.y0 as f32),
                egui::pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
}

fn choose_submenu_item(
    application: &mut NativeApplication,
    context: &egui::Context,
    target: egui::Pos2,
    submenu_key: &str,
    item_key: &str,
) {
    step(
        application,
        context,
        pointer(target, egui::PointerButton::Secondary),
    );
    let submenu_label = message(application, submenu_key, &[]);
    let output = step_until(application, context, submenu_key, |_, output| {
        submenu_rect(output, &submenu_label).is_some()
    });
    let parent = submenu_rect(&output, &submenu_label).unwrap();
    step(
        application,
        context,
        vec![egui::Event::PointerMoved(parent.center())],
    );
    let item_label = message(application, item_key, &[]);
    let beside = egui::Rect::from_min_max(
        egui::pos2(parent.right(), 0.0),
        egui::pos2(f32::INFINITY, f32::INFINITY),
    );
    let output = step_until(application, context, item_key, |_, output| {
        node_rect(output, &item_label, beside).is_some()
    });
    let item = node_rect(&output, &item_label, beside).unwrap();
    step(
        application,
        context,
        pointer(item.center(), egui::PointerButton::Primary),
    );
}

fn tab_title_point(
    application: &mut NativeApplication,
    context: &egui::Context,
    title: &str,
) -> egui::Pos2 {
    let output = step_until(application, context, title, |_, output| {
        node_rect(output, title, tab_bar()).is_some()
    });
    node_rect(&output, title, tab_bar()).unwrap().center()
}

fn is_html_preview_requested(application: &NativeApplication, path: &str) -> bool {
    let previews = &application.preview_state.web_previews;
    previews
        .active_request()
        .is_some_and(|request| request.path == path)
        || previews.error(path).is_some()
}

fn png_bytes() -> Vec<u8> {
    let mut bytes = Vec::new();
    image::RgbaImage::from_pixel(1, 1, image::Rgba([0, 0, 255, 255]))
        .write_to(
            &mut std::io::Cursor::new(&mut bytes),
            image::ImageFormat::Png,
        )
        .unwrap();
    bytes
}

#[test]
fn 실제_app_탐색기_클릭은_html_htm_svg_csv를_편집기로_png_pdf_xlsx를_미리보기로_그린다() {
    const TEXT_FILES: [(&str, &str); 4] = [
        (HTML_FILE, HTML_TEXT),
        ("legacy.htm", "synthetic htm text"),
        ("icon.svg", "synthetic svg text"),
        ("table.csv", "synthetic csv text"),
    ];
    const IMAGE_FILE: &str = "pic.png";
    const PDF_FILE: &str = "doc.pdf";
    const SHEET_FILE: &str = "book.xlsx";
    let (mut fixture, state, project, _, root) = project_state(
        "open-default-explorer",
        &[
            TEXT_FILES[0],
            TEXT_FILES[1],
            TEXT_FILES[2],
            TEXT_FILES[3],
            (PDF_FILE, "synthetic pdf bytes"),
            (SHEET_FILE, "synthetic xlsx bytes"),
        ],
        false,
    );
    std::fs::write(root.join(IMAGE_FILE), png_bytes()).unwrap();
    let context = launch(&mut fixture, state);
    let application = fixture.application.as_mut().unwrap();
    let path_of = |name: &str| root.join(name).to_str().unwrap().to_owned();

    for (name, text) in TEXT_FILES {
        let path = path_of(name);
        click_row(application, &context, name);
        step_until(application, &context, name, |application, output| {
            active_file(application, &project).is_some_and(|(active, _)| active == path)
                && application.files.contains_key(&path)
                && texts(output).contains(&text.to_owned())
        });
        assert_eq!(
            application.preview_state.open_with.surface(&path),
            Surface::Editor,
            "{name}"
        );
    }

    let image = path_of(IMAGE_FILE);
    click_row(application, &context, IMAGE_FILE);
    step_until(application, &context, IMAGE_FILE, |application, output| {
        active_file(application, &project).is_some_and(|(active, _)| active == image)
            && application
                .preview_state
                .previews
                .texture(&image)
                .is_some_and(|texture| {
                    output
                        .shapes
                        .iter()
                        .any(|clipped| clipped.shape.texture_id() == texture.id())
                })
    });
    assert!(!application.files.contains_key(&image));

    let pdf = path_of(PDF_FILE);
    let pdf_failure = message(application, "preview.pdf.loadFailed", &[]);
    click_row(application, &context, PDF_FILE);
    step_until(application, &context, PDF_FILE, |application, output| {
        active_file(application, &project).is_some_and(|(active, _)| active == pdf)
            && texts(output).contains(&pdf_failure)
    });
    assert_eq!(
        application.preview_state.open_with.surface(&pdf),
        Surface::Preview(PreviewKind::Pdf)
    );
    assert!(!application.files.contains_key(&pdf));

    let sheet = path_of(SHEET_FILE);
    click_row(application, &context, SHEET_FILE);
    step_until(application, &context, SHEET_FILE, |application, _| {
        active_tab_of(application, &project, &sheet).is_some_and(|tab| {
            let previews = &application.preview_state.spreadsheet_previews;
            previews.workbook(&tab).is_some() || previews.error(&tab).is_some()
        })
    });
    assert_eq!(
        application.preview_state.open_with.surface(&sheet),
        Surface::Preview(PreviewKind::Spreadsheet)
    );
    assert!(!application.files.contains_key(&sheet));
}

#[test]
fn 실제_app_html은_탐색기_우클릭과_탭_다시열기로_미리보기와_편집기를_오가고_탭을_닫으면_편집기_기본으로_돌아온다()
 {
    let Launched {
        mut fixture,
        context,
        project,
        root,
        ..
    } = launch_project("open-default-menu", &[(HTML_FILE, HTML_TEXT)], false);
    let application = fixture.application.as_mut().unwrap();
    let page = root.join(HTML_FILE).to_str().unwrap().to_owned();
    let is_preview_drawn = |application: &NativeApplication, output: &egui::FullOutput| {
        application.preview_state.open_with.surface(&page) == Surface::Preview(PreviewKind::Html)
            && is_html_preview_requested(application, &page)
            && !texts(output).contains(&HTML_TEXT.to_owned())
    };
    let is_editor_drawn = |application: &NativeApplication, output: &egui::FullOutput| {
        application.preview_state.open_with.surface(&page) == Surface::Editor
            && application.files.contains_key(&page)
            && texts(output).contains(&HTML_TEXT.to_owned())
    };

    let output = step_until(application, &context, "tree", |_, output| {
        sidebar_node(output, HTML_FILE).is_some()
    });
    let row = row_point(sidebar_node(&output, HTML_FILE).unwrap());
    choose_submenu_item(
        application,
        &context,
        row,
        "explorer.openWith",
        "explorer.openWithPreview",
    );
    step_until(
        application,
        &context,
        "explorer preview",
        |application, output| {
            active_file(application, &project) == Some((page.clone(), false))
                && is_preview_drawn(application, output)
        },
    );
    assert!(!application.files.contains_key(&page));

    for (item_key, is_editor) in [
        ("explorer.openWithEditor", true),
        ("explorer.openWithPreview", false),
    ] {
        let title = tab_title_point(application, &context, HTML_FILE);
        choose_submenu_item(
            application,
            &context,
            title,
            "tab.reopenEditorWith",
            item_key,
        );
        step_until(application, &context, item_key, |application, output| {
            let is_drawn = if is_editor {
                is_editor_drawn(application, output)
            } else {
                is_preview_drawn(application, output)
            };
            file_tabs(application, &project, &page) == 1 && is_drawn
        });
    }

    let title = tab_title_point(application, &context, HTML_FILE);
    step(
        application,
        &context,
        pointer(title, egui::PointerButton::Secondary),
    );
    let close = message(application, "tab.close", &[]);
    click_label(application, &context, &close, |_| egui::Rect::EVERYTHING);
    step_until(application, &context, "closed", |application, _| {
        file_tabs(application, &project, &page) == 0
            && application.preview_state.open_with.surface(&page) == Surface::Editor
    });
    click_row(application, &context, HTML_FILE);
    step_until(
        application,
        &context,
        "reopened editor",
        |application, output| {
            active_file(application, &project).is_some_and(|(active, _)| active == page)
                && is_editor_drawn(application, output)
        },
    );
}

#[test]
fn 실제_app_검색_결과로_html_줄에_들어가면_편집기에서_그_줄로_가고_미리보기를_고른_경로는_미리보기를_유지한다()
 {
    let contents = format!("{HTML_TEXT}\n{NEEDLE_LINE}\n");
    let Launched {
        mut fixture,
        context,
        project,
        root,
        ..
    } = launch_project(
        "open-default-search",
        &[(HTML_FILE, contents.as_str())],
        false,
    );
    let application = fixture.application.as_mut().unwrap();
    let page = root.join(HTML_FILE).to_str().unwrap().to_owned();
    let line_offset = contents.find(NEEDLE_LINE).unwrap();
    step_until(application, &context, "tree", |_, output| {
        sidebar_node(output, HTML_FILE).is_some()
    });
    application.services.state.settings.write().search_on_type = false;
    let search_title = message(application, "search.title", &[]);
    let output = step(application, &context, Vec::new());
    let search_tab =
        role_rect(&output, egui::accesskit::Role::Tab, &search_title).expect("search tab");
    click(application, &context, search_tab);
    step(
        application,
        &context,
        vec![egui::Event::Text(NEEDLE.into())],
    );
    step(
        application,
        &context,
        key(egui::Key::Enter, egui::Modifiers::NONE),
    );
    let result_row = format!("2 {NEEDLE_LINE}");
    let output = step_until(application, &context, "results", |_, output| {
        node_rect(output, &result_row, egui::Rect::EVERYTHING).is_some()
    });
    let row = node_rect(&output, &result_row, egui::Rect::EVERYTHING).unwrap();
    click(application, &context, row);
    step_until(application, &context, "revealed line", |application, _| {
        if active_file(application, &project).is_none_or(|(active, _)| active != page) {
            return false;
        }
        let Some(document) = application.files.get(&page) else {
            return false;
        };
        let tab = {
            let layouts = application.services.state.layouts.read();
            let layout = &layouts[&project];
            taide_native_ui::snapshot::active_tab(&layout.root, &layout.focused_pane)
                .map(|tab| tab.id.clone())
        };
        application
            .store
            .views()
            .for_document(document.id)
            .find(|view| Some(&view.key.tab) == tab.as_ref())
            .and_then(|view| application.store.views().get(view.id))
            .and_then(|state| {
                state
                    .selection
                    .selections
                    .get(state.selection.primary)
                    .cloned()
            })
            .is_some_and(|selection| selection.head == line_offset)
    });
    assert_eq!(
        application.preview_state.open_with.surface(&page),
        Surface::Editor
    );

    application
        .preview_state
        .open_with
        .set(page.clone(), Mode::Preview);
    click(application, &context, row);
    step_until(
        application,
        &context,
        "remembered preview",
        |application, _| is_html_preview_requested(application, &page),
    );
    for _ in 0..SETTLE_FRAMES {
        step(application, &context, Vec::new());
    }
    assert_eq!(
        active_file(application, &project).map(|(active, _)| active),
        Some(page.clone())
    );
    assert_eq!(
        application.preview_state.open_with.surface(&page),
        Surface::Preview(PreviewKind::Html)
    );
}
