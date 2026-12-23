use eframe::egui;
use taide_model::ids::PaneId;
use taide_model::layout::{PaneNode, SplitDir};
use taide_native_ui::button_audit::{self, Kind};
use taide_native_ui::presentation;

use crate::application::preview_tests::{file_tab, leaf, open, wait};
use crate::application::project_rail_tests::{node_rect, step};

const PRECISION: f32 = 0.3;
const DECK_FILE: &str = "deck.pptx";
const DECK_TEXTS: [&str; 2] = ["one", "two"];
const SLIDES: usize = 3;
const DISCLAIMER: &str = "preview.presentation.layoutDisclaimer";
const WRAPPING_DISCLAIMER_COPIES: usize = 4;
const LONG_FILE: &str = "long.xls";
const LONG_ROWS: usize = 501;
const SHEETS: [&str; 3] = ["First", "Second sheet", "Third"];
const SPLITS: [[f32; 2]; 2] = [[30.0, 70.0], [70.0, 30.0]];
const ORIGINAL_BAND_PADDING_X: f32 = 12.0;
const ORIGINAL_BAND_PADDING_Y: f32 = 6.0;
const ORIGINAL_BAND_GAP: f32 = 8.0;
const ORIGINAL_ICON: f32 = 14.0;
const ORIGINAL_TEXT_XS_LINE: f32 = 16.0;
const ORIGINAL_TEXT_SM_LINE: f32 = 20.0;
const ORIGINAL_BAND_ALPHA: f32 = 0.15;
const ORIGINAL_SIDEBAR: f32 = 192.0;
const ORIGINAL_BORDER: f32 = 1.0;
const ORIGINAL_SIDEBAR_PADDING_Y: f32 = 4.0;
const ORIGINAL_SLIDE: f32 = 28.0;
const ORIGINAL_SLIDE_PADDING_X: f32 = 12.0;
const ORIGINAL_BODY_PADDING_X: f32 = 16.0;
const ORIGINAL_BODY_PADDING_Y: f32 = 12.0;
const ORIGINAL_BODY_GAP: f32 = 8.0;
const ORIGINAL_TABS_HEIGHT: f32 = 33.0;
const ORIGINAL_TABS_PADDING_X: f32 = 8.0;
const ORIGINAL_TABS_PADDING_Y: f32 = 4.0;
const ORIGINAL_TAB_HEIGHT: f32 = 24.0;
const ORIGINAL_TAB_GAP: f32 = 4.0;
const ORIGINAL_TAB_RADIUS: u8 = 4;
const ORIGINAL_NOTICE_HEIGHT: f32 = 25.0;
const ORIGINAL_NOTICE_PADDING_X: f32 = 12.0;
const ORIGINAL_NOTICE_PADDING_Y: f32 = 4.0;
const ORIGINAL_CELL_HEIGHT: f32 = 25.0;
const PRESENTATION_MEASURED: usize = 14;
const SPREADSHEET_MEASURED: usize = 10;

fn deck() -> Vec<u8> {
    let mut writer = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let paragraphs = DECK_TEXTS
        .map(|text| format!("<a:p><a:t>{text}</a:t></a:p>"))
        .concat();
    for index in 1..=SLIDES {
        writer
            .start_file(
                format!("ppt/slides/slide{index}.xml"),
                zip::write::SimpleFileOptions::default(),
            )
            .unwrap();
        std::io::Write::write_all(
            &mut writer,
            format!("<p:sld>{paragraphs}</p:sld>").as_bytes(),
        )
        .unwrap();
    }
    writer.finish().unwrap().into_inner()
}

fn workbook() -> String {
    let sheets = SHEETS
        .map(|name| {
            let rows = (0..LONG_ROWS)
                .map(|row| {
                    format!("<Row><Cell><Data ss:Type=\"String\">{name}-{row}</Data></Cell></Row>")
                })
                .collect::<String>();
            format!("<Worksheet ss:Name=\"{name}\"><Table>{rows}</Table></Worksheet>")
        })
        .concat();
    format!(
        "<Workbook xmlns:ss=\"urn:schemas-microsoft-com:office:spreadsheet\">{sheets}</Workbook>"
    )
}

fn texts(output: &egui::FullOutput) -> Vec<(&str, egui::Rect)> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => Some((
                text.galley.text(),
                text.galley.rect.translate(text.pos.to_vec2()),
            )),
            _ => None,
        })
        .collect()
}

fn text_in(output: &egui::FullOutput, area: egui::Rect, wanted: &str) -> egui::Rect {
    texts(output)
        .into_iter()
        .find(|(text, rect)| *text == wanted && area.contains(rect.center()))
        .unwrap_or_else(|| panic!("no {wanted:?} in {area:?}: {:?}", texts(output)))
        .1
}

fn filled(output: &egui::FullOutput, fill: egui::Color32) -> Vec<&egui::epaint::RectShape> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) if rect.fill == fill => Some(rect),
            _ => None,
        })
        .collect()
}

fn has_line(
    output: &egui::FullOutput,
    color: egui::Color32,
    start: egui::Pos2,
    end: egui::Pos2,
) -> bool {
    output.shapes.iter().any(|clipped| {
        matches!(&clipped.shape, egui::Shape::LineSegment { points, stroke }
            if stroke.color == color
                && stroke.width == ORIGINAL_BORDER
                && (points[0] - start).length() <= PRECISION
                && (points[1] - end).length() <= PRECISION)
    })
}

fn expect(found: &mut Vec<String>, what: &str, actual: f32, wanted: f32) {
    if (actual - wanted).abs() > PRECISION {
        found.push(format!("{what}: {actual} instead of {wanted}"));
    }
}

fn split(sizes: [f32; 2], files: [&str; 2], root: &std::path::Path) -> PaneNode {
    PaneNode::Split {
        id: PaneId::new(),
        dir: SplitDir::Horizontal,
        children: files
            .map(|file| leaf(vec![file_tab(&root.join(file))]))
            .into(),
        sizes: sizes.into(),
    }
}

#[test]
fn 실제_app_presentation_안내_띠와_슬라이드_목록과_본문은_원본_px_3_py_1_5_gap_2_w_48_px_4_py_3처럼_놓이고_띠_내용은_세로_가운데다()
 {
    let mut found = Vec::new();
    for sizes in SPLITS {
        let (mut fixture, context, _) = open("presentation-toolbar", |root| {
            std::fs::write(root.join(DECK_FILE), deck()).unwrap();
            std::fs::write(root.join(LONG_FILE), workbook()).unwrap();
            split(sizes, [LONG_FILE, DECK_FILE], root)
        });
        let application = fixture.application.as_mut().unwrap();
        let slides = (1..=SLIDES)
            .map(|index| {
                presentation::message(
                    &application.locale,
                    "preview.presentation.slideLabel",
                    &[("index", &index.to_string())],
                )
            })
            .collect::<Vec<_>>();
        wait(application, &context, "deck outline", |_, output| {
            node_rect(output, &slides[0], egui::Rect::EVERYTHING).is_some()
        });
        let mut message = presentation::message(&application.locale, DISCLAIMER, &[]);
        let is_wrapping = sizes == SPLITS[1];
        if is_wrapping {
            message = vec![message; WRAPPING_DISCLAIMER_COPIES].join(" ");
            application
                .locale
                .messages
                .insert(DISCLAIMER.into(), message.clone());
        }
        let output = step(application, &context, Vec::new());
        let appearance = &application.preview_state.presentation_appearance;
        let bands = filled(
            &output,
            appearance.warning.gamma_multiply(ORIGINAL_BAND_ALPHA),
        );
        let [band] = bands[..] else {
            panic!("one disclaimer band: {bands:?}");
        };
        let band = band.rect;
        let what = format!("{} wide", band.width());
        let mut measured = 0;
        let disclaimer = text_in(&output, band, &message);
        let lines = (disclaimer.height() / ORIGINAL_TEXT_XS_LINE).round();
        assert_eq!(lines > 1.0, is_wrapping, "{disclaimer:?}");
        expect(
            &mut found,
            &format!("{what} band height"),
            band.height(),
            2.0 * ORIGINAL_BAND_PADDING_Y + lines * ORIGINAL_TEXT_XS_LINE,
        );
        expect(
            &mut found,
            &format!("{what} disclaimer center"),
            disclaimer.center().y,
            band.center().y,
        );
        expect(
            &mut found,
            &format!("{what} disclaimer left"),
            disclaimer.left(),
            band.left() + ORIGINAL_BAND_PADDING_X + ORIGINAL_ICON + ORIGINAL_BAND_GAP,
        );
        measured += 2;
        let icon = output
            .shapes
            .iter()
            .filter(|clipped| match &clipped.shape {
                egui::Shape::Text(_) | egui::Shape::Rect(_) => false,
                shape => band.contains_rect(shape.visual_bounding_rect()),
            })
            .map(|clipped| clipped.shape.visual_bounding_rect())
            .reduce(|all, part| all.union(part))
            .expect("the alert icon");
        let slot = egui::Rect::from_min_size(
            egui::pos2(
                band.left() + ORIGINAL_BAND_PADDING_X,
                band.center().y - ORIGINAL_ICON / 2.0,
            ),
            egui::Vec2::splat(ORIGINAL_ICON),
        );
        for (side, actual, wanted) in [
            ("icon center y", icon.center().y, slot.center().y),
            ("icon center x", icon.center().x, slot.center().x),
        ] {
            expect(&mut found, &format!("{what} {side}"), actual, wanted);
        }
        measured += 1;

        let pane = egui::Rect::from_x_y_ranges(
            band.left().round()..=band.right(),
            band.bottom()..=f32::INFINITY,
        );
        let sidebar_right = pane.left() + ORIGINAL_SIDEBAR;
        for (index, label) in slides.iter().enumerate() {
            let slide = node_rect(&output, label, egui::Rect::EVERYTHING)
                .unwrap_or_else(|| panic!("no {label} below {band:?}"));
            let top = band.bottom() + ORIGINAL_SIDEBAR_PADDING_Y + index as f32 * ORIGINAL_SLIDE;
            let text = text_in(&output, slide, label);
            for (side, actual, wanted) in [
                ("top", slide.top(), top),
                ("height", slide.height(), ORIGINAL_SLIDE),
                ("left", slide.left(), pane.left()),
                ("right", slide.right(), sidebar_right - ORIGINAL_BORDER),
                (
                    "text left",
                    text.left(),
                    pane.left() + ORIGINAL_SLIDE_PADDING_X,
                ),
                ("text center", text.center().y, slide.center().y),
            ] {
                expect(
                    &mut found,
                    &format!("{what} slide {index} {side}"),
                    actual,
                    wanted,
                );
            }
            measured += 2;
        }
        let bottom = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::LineSegment { points, stroke }
                    if stroke.color == appearance.border
                        && points[0].x == points[1].x
                        && (points[0].x - (sidebar_right - ORIGINAL_BORDER / 2.0)).abs()
                            <= ORIGINAL_BORDER / 2.0 =>
                {
                    Some(points[0].y)
                }
                _ => None,
            });
        match bottom {
            Some(top) => expect(
                &mut found,
                &format!("{what} sidebar border top"),
                top,
                band.bottom(),
            ),
            None => found.push(format!("{what}: no border-r at {sidebar_right}")),
        }
        measured += 1;
        for (index, text) in DECK_TEXTS.into_iter().enumerate() {
            let line = text_in(&output, pane, text);
            for (side, actual, wanted) in [
                ("left", line.left(), sidebar_right + ORIGINAL_BODY_PADDING_X),
                (
                    "top",
                    line.top(),
                    band.bottom()
                        + ORIGINAL_BODY_PADDING_Y
                        + index as f32 * (ORIGINAL_TEXT_SM_LINE + ORIGINAL_BODY_GAP),
                ),
                ("height", line.height(), ORIGINAL_TEXT_SM_LINE),
            ] {
                expect(
                    &mut found,
                    &format!("{what} paragraph {index} {side}"),
                    actual,
                    wanted,
                );
            }
            measured += 2;
        }
        assert_eq!(measured, PRESENTATION_MEASURED);
    }
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn 실제_app_spreadsheet_시트_탭은_원본_rounded_sm_px_2_py_1이고_잘림_안내는_내용_24_아래에_테두리_1을_더한_25px이며_표는_그_아래에서_시작한다()
 {
    let mut found = Vec::new();
    let (mut fixture, context, _) = open("spreadsheet-toolbar", |root| {
        std::fs::write(root.join(LONG_FILE), workbook()).unwrap();
        leaf(vec![file_tab(&root.join(LONG_FILE))])
    });
    let application = fixture.application.as_mut().unwrap();
    let first_cell = format!("{}-0", SHEETS[0]);
    wait(application, &context, "sheet rows", |_, output| {
        texts(output).iter().any(|(text, _)| *text == first_cell)
    });
    let output = step(application, &context, Vec::new());
    let appearance = &application.preview_state.spreadsheet_appearance;
    let mut tabs = button_audit::controls(
        &output,
        egui::Rect::EVERYTHING,
        &[egui::accesskit::Role::Tab],
    )
    .into_iter()
    .filter(|tab| SHEETS.contains(&tab.label.as_str()))
    .collect::<Vec<_>>();
    tabs.sort_by(|a, b| a.rect.left().total_cmp(&b.rect.left()));
    assert_eq!(tabs.len(), SHEETS.len(), "{tabs:#?}");
    let row = filled(&output, appearance.header)
        .into_iter()
        .map(|rect| rect.rect)
        .filter(|rect| rect.contains_rect(tabs[0].rect))
        .min_by(|a, b| a.area().total_cmp(&b.area()))
        .expect("the tab row");
    found.extend(button_audit::findings(&tabs, |_| true));
    let mut measured = 0;
    let mut left = row.left() + ORIGINAL_TABS_PADDING_X;
    for tab in &tabs {
        assert_eq!(tab.of_kind(Kind::Text).count(), 1, "{tab:?}");
        for (side, actual, wanted) in [
            ("left", tab.rect.left(), left),
            ("top", tab.rect.top(), row.top() + ORIGINAL_TABS_PADDING_Y),
            ("height", tab.rect.height(), ORIGINAL_TAB_HEIGHT),
        ] {
            expect(
                &mut found,
                &format!("tab {} {side}", tab.label),
                actual,
                wanted,
            );
        }
        left = tab.rect.right() + ORIGINAL_TAB_GAP;
        measured += 2;
    }
    expect(
        &mut found,
        "tab row height",
        row.height(),
        ORIGINAL_TABS_HEIGHT,
    );
    measured += 1;
    let selected = filled(&output, appearance.selected_background)
        .into_iter()
        .find(|rect| rect.rect == tabs[0].rect)
        .expect("the selected tab background");
    if selected.corner_radius != egui::CornerRadius::same(ORIGINAL_TAB_RADIUS) {
        found.push(format!(
            "selected tab {:?} instead of rounded-sm {ORIGINAL_TAB_RADIUS}",
            selected.corner_radius
        ));
    }

    let shown = LONG_ROWS - 1;
    let notice = presentation::message(
        &application.locale,
        "preview.spreadsheet.truncatedNotice",
        &[
            ("shown", &shown.to_string()),
            ("total", &LONG_ROWS.to_string()),
        ],
    );
    let text = text_in(&output, egui::Rect::EVERYTHING, &notice);
    let band = filled(&output, appearance.header)
        .into_iter()
        .map(|rect| rect.rect)
        .find(|rect| rect.contains_rect(text))
        .expect("the notice band");
    let cell = text_in(&output, egui::Rect::EVERYTHING, &first_cell);
    for (what, actual, wanted) in [
        ("notice top", band.top(), row.bottom()),
        ("notice height", band.height(), ORIGINAL_NOTICE_HEIGHT),
        (
            "notice text left",
            text.left(),
            band.left() + ORIGINAL_NOTICE_PADDING_X,
        ),
        (
            "notice text top",
            text.top(),
            band.top() + ORIGINAL_NOTICE_PADDING_Y,
        ),
        ("notice text line", text.height(), ORIGINAL_TEXT_XS_LINE),
        (
            "first cell center",
            cell.center().y,
            row.bottom()
                + ORIGINAL_NOTICE_HEIGHT
                + ORIGINAL_BORDER
                + (ORIGINAL_CELL_HEIGHT - ORIGINAL_BORDER) / 2.0,
        ),
    ] {
        expect(&mut found, what, actual, wanted);
    }
    measured += 2;
    let border = row.bottom() + ORIGINAL_NOTICE_HEIGHT - ORIGINAL_BORDER / 2.0;
    if !has_line(
        &output,
        appearance.status.border,
        egui::pos2(row.left(), border),
        egui::pos2(row.right(), border),
    ) {
        found.push(format!("no border-b line under the notice at {border}"));
    }
    measured += 1;
    assert_eq!(measured, SPREADSHEET_MEASURED);
    assert!(found.is_empty(), "{found:#?}");
}
