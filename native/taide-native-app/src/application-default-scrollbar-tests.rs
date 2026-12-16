use std::path::{Path, PathBuf};

use eframe::egui;
use taide_model::ids::PaneId;
use taide_model::layout::{PaneNode, SplitDir};
use taide_native_ui::presentation;
use taide_native_ui::ui_tokens::Tokens;

use crate::application::preview_tests::{file_tab, leaf, open, wait};
use crate::application::project_rail_tests::{node_rect, step};

const ORIGINAL_SCROLLBAR_SIZE: f32 = 10.0;
const ORIGINAL_BORDER_WIDTH: f32 = 1.0;
const ORIGINAL_BREADCRUMBS_HEIGHT: f32 = 32.0;
const ORIGINAL_BREADCRUMBS_PADDING_X: f32 = 8.0;
const ORIGINAL_SHEET_TABS_PADDING_Y: f32 = 4.0;
const ORIGINAL_SHEET_TAB_HEIGHT: f32 = 24.0;
const TOLERANCE: f32 = 0.5;
const DEEP_DIRECTORIES: usize = 12;
const DEEP_FILE: &str = "deep.txt";
const MANY_SHEETS: usize = 24;
const MANY_SHEETS_FILE: &str = "many.xls";
const ONE_SHEET_FILE: &str = "one.xls";
const ONE_SHEET: &str = "OnlySheet";
const PANE_HALF: f32 = 100.0 / 2.0;

fn near(actual: f32, expected: f32) -> bool {
    (actual - expected).abs() <= TOLERANCE
}

fn everywhere() -> egui::Rect {
    egui::Rect::from_min_max(
        egui::pos2(f32::NEG_INFINITY, f32::NEG_INFINITY),
        egui::pos2(f32::INFINITY, f32::INFINITY),
    )
}

fn filled_within(
    output: &egui::FullOutput,
    fill: egui::Color32,
    area: egui::Rect,
) -> Vec<egui::Rect> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) if rect.fill == fill && area.contains_rect(rect.rect) => {
                Some(rect.rect)
            }
            _ => None,
        })
        .collect()
}

fn text_within(output: &egui::FullOutput, text: &str, area: egui::Rect) -> Option<egui::Rect> {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.text() == text && area.contains(shape.pos) => {
                Some(shape.galley.rect.translate(shape.pos.to_vec2()))
            }
            _ => None,
        })
}

fn has_rect(rects: &[egui::Rect], expected: egui::Rect) -> bool {
    rects.iter().any(|rect| {
        near(rect.left(), expected.left())
            && near(rect.right(), expected.right())
            && near(rect.top(), expected.top())
            && near(rect.bottom(), expected.bottom())
    })
}

fn bar_above_border(row: egui::Rect) -> egui::Rect {
    egui::Rect::from_min_max(
        egui::pos2(
            row.left(),
            row.bottom() - ORIGINAL_BORDER_WIDTH - ORIGINAL_SCROLLBAR_SIZE,
        ),
        egui::pos2(row.right(), row.bottom() - ORIGINAL_BORDER_WIDTH),
    )
}

fn deep_file(root: &Path) -> PathBuf {
    let directory = (0..DEEP_DIRECTORIES).fold(root.to_path_buf(), |path, index| {
        path.join(format!("directory_segment_{index:02}"))
    });
    std::fs::create_dir_all(&directory).unwrap();
    let file = directory.join(DEEP_FILE);
    std::fs::write(&file, "deep\n").unwrap();
    file
}

fn sheet_name(index: usize) -> String {
    format!("LongSheetName_{index:02}")
}

fn workbook(names: &[String]) -> String {
    let sheets = names
        .iter()
        .map(|name| {
            format!(
                "<Worksheet ss:Name=\"{name}\"><Table><Row><Cell><Data ss:Type=\"String\">{name}-cell</Data></Cell></Row></Table></Worksheet>"
            )
        })
        .collect::<String>();
    format!(
        "<Workbook xmlns:ss=\"urn:schemas-microsoft-com:office:spreadsheet\">{sheets}</Workbook>"
    )
}

#[test]
fn 실제_app_breadcrumb_경로가_넘치면_원본_h_8_overflow_x_auto처럼_border_b_바로_위_10px_기본_막대를_32px_안에_그리고_항목을_남은_21px_가운데에_둔다()
 {
    let (mut fixture, context, _) = open("breadcrumbs-scrollbar", |root| {
        leaf(vec![file_tab(&deep_file(root))])
    });
    let application = fixture.application.as_mut().unwrap();
    let title = presentation::message(&application.locale, "breadcrumbs.title", &[]);
    let first = "directory_segment_00";
    let output = wait(
        application,
        &context,
        "breadcrumb path painted",
        |_, output| {
            node_rect(output, &title, everywhere())
                .is_some_and(|strip| text_within(output, first, strip).is_some())
        },
    );
    let tokens = Tokens::resolve(&context);
    assert_ne!(
        tokens.scrollbar_thumb, tokens.scrollbar_thumb_hover,
        "the theme tells thumb and hover apart"
    );
    let strip = node_rect(&output, &title, everywhere()).unwrap();
    let thumbs = filled_within(&output, tokens.scrollbar_thumb, strip);
    let [thumb] = thumbs[..] else {
        panic!("one horizontal scrollbar.thumb thumb inside the breadcrumbs {strip:?}: {thumbs:?}");
    };
    let bar = bar_above_border(strip);
    let segment = text_within(&output, first, strip).unwrap();
    let mut failures = Vec::new();
    for (what, actual, expected) in [
        ("strip height", strip.height(), ORIGINAL_BREADCRUMBS_HEIGHT),
        ("thumb top", thumb.top(), bar.top()),
        ("thumb bottom", thumb.bottom(), bar.bottom()),
        ("thumb left", thumb.left(), bar.left()),
        (
            "segment center",
            segment.center().y,
            strip.top()
                + (ORIGINAL_BREADCRUMBS_HEIGHT - ORIGINAL_BORDER_WIDTH - ORIGINAL_SCROLLBAR_SIZE)
                    / 2.0,
        ),
    ] {
        if !near(actual, expected) {
            failures.push(format!("{what} {actual} instead of {expected}"));
        }
    }
    if segment.left() < strip.left() + ORIGINAL_BREADCRUMBS_PADDING_X {
        failures.push(format!(
            "the path starts px-2 inside the strip: {segment:?}"
        ));
    }
    if !has_rect(&filled_within(&output, tokens.scrollbar_track, strip), bar) {
        failures.push(format!("no scrollbar.track track over {bar:?}"));
    }
    let hovered = step(
        application,
        &context,
        vec![egui::Event::PointerMoved(thumb.center())],
    );
    if !has_rect(
        &filled_within(&hovered, tokens.scrollbar_thumb_hover, strip),
        thumb,
    ) {
        failures.push("a hovered thumb is scrollbar.thumbHover".into());
    }
    assert!(failures.is_empty(), "strip {strip:?}: {failures:#?}");
}

#[test]
fn 실제_app_spreadsheet_시트_탭_줄이_넘치면_원본_overflow_x_auto_py_1_border_b처럼_아래_padding_밑에_10px_기본_막대를_더하고_넘치지_않으면_33px이다()
 {
    let names = (0..MANY_SHEETS).map(sheet_name).collect::<Vec<_>>();
    let (mut fixture, context, _) = open("sheet-tabs-scrollbar", |root| {
        std::fs::write(root.join(MANY_SHEETS_FILE), workbook(&names)).unwrap();
        std::fs::write(root.join(ONE_SHEET_FILE), workbook(&[ONE_SHEET.into()])).unwrap();
        PaneNode::Split {
            id: PaneId::new(),
            dir: SplitDir::Horizontal,
            children: vec![
                leaf(vec![file_tab(&root.join(MANY_SHEETS_FILE))]),
                leaf(vec![file_tab(&root.join(ONE_SHEET_FILE))]),
            ],
            sizes: vec![PANE_HALF, PANE_HALF],
        }
    });
    let application = fixture.application.as_mut().unwrap();
    let first = sheet_name(0);
    let output = wait(application, &context, "sheet tabs painted", |_, output| {
        node_rect(output, &first, everywhere()).is_some()
            && node_rect(output, ONE_SHEET, everywhere()).is_some()
    });
    let tokens = Tokens::resolve(&context);
    let appearance = &application.preview_state.spreadsheet_appearance;
    let header = appearance.header;
    let border = appearance.status.border;
    let row_of = |tab: egui::Rect| {
        filled_within(&output, header, everywhere())
            .into_iter()
            .filter(|row| row.contains_rect(tab))
            .min_by(|left, right| left.area().total_cmp(&right.area()))
            .unwrap_or_else(|| panic!("a bg-editor-widget-background row around {tab:?}"))
    };
    let borders = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::LineSegment { points, stroke } if stroke.color == border => Some(*points),
            _ => None,
        })
        .collect::<Vec<_>>();
    let has_border_b = |row: egui::Rect| {
        borders.iter().any(|[start, end]| {
            near(start.y, row.bottom() - ORIGINAL_BORDER_WIDTH / 2.0)
                && near(end.y, start.y)
                && near(start.x, row.left())
                && near(end.x, row.right())
        })
    };
    let mut failures = Vec::new();

    let one = node_rect(&output, ONE_SHEET, everywhere()).unwrap();
    let one_row = row_of(one);
    for (what, actual, expected) in [
        (
            "one-sheet tab height",
            one.height(),
            ORIGINAL_SHEET_TAB_HEIGHT,
        ),
        (
            "one-sheet tab top",
            one.top(),
            one_row.top() + ORIGINAL_SHEET_TABS_PADDING_Y,
        ),
        (
            "one-sheet row height",
            one_row.height(),
            2.0 * ORIGINAL_SHEET_TABS_PADDING_Y + ORIGINAL_SHEET_TAB_HEIGHT + ORIGINAL_BORDER_WIDTH,
        ),
    ] {
        if !near(actual, expected) {
            failures.push(format!("{what} {actual} instead of {expected}"));
        }
    }
    if !filled_within(&output, tokens.scrollbar_thumb, one_row).is_empty() {
        failures.push(format!("a bar in the fitting row {one_row:?}"));
    }
    if !has_border_b(one_row) {
        failures.push(format!(
            "border-b is the last 1px row of {one_row:?}: {borders:?}"
        ));
    }

    let tab = node_rect(&output, &first, everywhere()).unwrap();
    let row = row_of(tab);
    let thumbs = filled_within(&output, tokens.scrollbar_thumb, row);
    let [thumb] = thumbs[..] else {
        panic!(
            "one horizontal scrollbar.thumb thumb in the overflowing sheet tabs {row:?}: {thumbs:?} {failures:#?}"
        );
    };
    let bar = bar_above_border(row);
    for (what, actual, expected) in [
        (
            "tab top",
            tab.top(),
            row.top() + ORIGINAL_SHEET_TABS_PADDING_Y,
        ),
        (
            "thumb top",
            thumb.top(),
            tab.bottom() + ORIGINAL_SHEET_TABS_PADDING_Y,
        ),
        ("thumb bottom", thumb.bottom(), bar.bottom()),
        ("thumb left", thumb.left(), bar.left()),
        (
            "row height",
            row.height(),
            2.0 * ORIGINAL_SHEET_TABS_PADDING_Y
                + ORIGINAL_SHEET_TAB_HEIGHT
                + ORIGINAL_SCROLLBAR_SIZE
                + ORIGINAL_BORDER_WIDTH,
        ),
    ] {
        if !near(actual, expected) {
            failures.push(format!("{what} {actual} instead of {expected}"));
        }
    }
    if !has_rect(&filled_within(&output, tokens.scrollbar_track, row), bar) {
        failures.push(format!("no scrollbar.track track over {bar:?}"));
    }
    if !has_border_b(row) {
        failures.push(format!(
            "border-b is the last 1px row of {row:?}: {borders:?}"
        ));
    }
    let hovered = step(
        application,
        &context,
        vec![egui::Event::PointerMoved(thumb.center())],
    );
    if !has_rect(
        &filled_within(&hovered, tokens.scrollbar_thumb_hover, row),
        thumb,
    ) {
        failures.push("a hovered thumb is scrollbar.thumbHover".into());
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
