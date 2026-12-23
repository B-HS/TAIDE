use eframe::egui::{self, Color32, Context, Event, Pos2, Rect, Vec2, pos2, vec2};
use taide_model::error::AppError;
use taide_model::ids::TabId;
use taide_model::locale::ResolvedLocale;

use super::Appearance;
use crate::preview::Failure;
use crate::preview_spreadsheet::{Cell, Sheet, Workbook};
use crate::{
    preview_hwp, preview_hwp_surface, preview_pdf, preview_pdf_surface,
    preview_presentation_surface, preview_spreadsheet_surface,
};

const SCREEN: Vec2 = vec2(1000.0, 700.0);
const PATH: &str = "synthetic.bin";
const FOREGROUND: Color32 = Color32::from_rgb(205, 214, 244);
const HEADER: Color32 = Color32::from_rgb(24, 24, 36);
const LINE: Color32 = Color32::from_rgb(1, 250, 1);
const CELL_LINE: Color32 = Color32::from_rgb(250, 1, 1);
const SELECTED: Color32 = Color32::from_rgb(70, 70, 90);
const HOVER: Color32 = Color32::from_rgb(40, 40, 60);
const PIXEL: f32 = 1.0;
const TOLERANCE: f32 = 0.51;

fn english() -> ResolvedLocale {
    ResolvedLocale {
        id: "en".into(),
        name: "English".into(),
        warnings: Vec::new(),
        messages: serde_json::from_str(include_str!(
            "../../../crates/taide-locale/resources/locales/en.json"
        ))
        .unwrap(),
    }
}

fn status() -> Appearance {
    Appearance {
        background: Color32::BLACK,
        border: LINE,
        foreground: FOREGROUND,
        muted: Color32::from_rgb(140, 140, 140),
    }
}

fn frame(
    context: &Context,
    screen: Vec2,
    time: f64,
    events: Vec<Event>,
    mut contents: impl FnMut(&mut egui::Ui),
) -> egui::FullOutput {
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen)),
            time: Some(time),
            events,
            ..Default::default()
        },
        &mut contents,
    );
    output.textures_delta.clear();
    output
}

fn filled(output: &egui::FullOutput, color: Color32) -> Vec<Rect> {
    fn visit(shape: &egui::Shape, color: Color32, found: &mut Vec<Rect>) {
        match shape {
            egui::Shape::Vec(shapes) => {
                shapes.iter().for_each(|shape| visit(shape, color, found));
            }
            egui::Shape::Rect(rect) if rect.fill == color => found.push(rect.rect),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &output.shapes {
        visit(&clipped.shape, color, &mut found);
    }
    found
}

fn text(output: &egui::FullOutput, label: &str) -> Rect {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.job.text == label => {
                Some(text.galley.rect.translate(text.pos.to_vec2()))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{label:?} is not painted"))
}

fn assert_centered_lines(output: &egui::FullOutput) {
    let findings = taide_native_ui::button_audit::line_box_findings(
        output,
        Rect::from_min_size(Pos2::ZERO, SCREEN),
    );
    assert!(findings.is_empty(), "{findings:#?}");
}

fn spreadsheet() -> preview_spreadsheet_surface::Appearance {
    preview_spreadsheet_surface::Appearance {
        status: status(),
        header: HEADER,
        selected_background: SELECTED,
        selected_foreground: FOREGROUND,
        inactive_foreground: FOREGROUND,
        hover: HOVER,
        cell_border: CELL_LINE,
        warning: Color32::YELLOW,
    }
}

fn show_sheet(rows: Vec<Vec<Cell>>, screen: Vec2) -> egui::FullOutput {
    let context = Context::default();
    let tab = TabId::new();
    let locale = english();
    let mut cache = crate::preview_spreadsheet_cache::Cache::default();
    let request = cache.begin(&tab, PATH).unwrap();
    cache.accept(
        request,
        Ok(Workbook {
            sheets: vec![Sheet {
                name: "Sheet1".into(),
                total_row_count: rows.len(),
                rows,
                truncated: false,
            }],
        }),
        0,
    );
    let mut output = egui::FullOutput::default();
    for _ in 0..2 {
        output = frame(&context, screen, 0.0, Vec::new(), |ui| {
            preview_spreadsheet_surface::show(
                ui,
                &mut cache,
                &tab,
                PATH,
                PATH,
                &locale,
                &spreadsheet(),
            );
        });
    }
    output
}

fn axis(lines: &[Rect], is_vertical: bool) -> Vec<f32> {
    let mut found = lines
        .iter()
        .filter(|line| {
            if is_vertical {
                line.width() == PIXEL && line.height() > PIXEL
            } else {
                line.height() == PIXEL && line.width() > PIXEL
            }
        })
        .map(|line| if is_vertical { line.left() } else { line.top() })
        .collect::<Vec<_>>();
    found.sort_by(f32::total_cmp);
    found.dedup();
    found
}

#[test]
fn 시트_표는_원본_border_collapse처럼_칸_사이에_1px_선_하나만_두고_남는_폭을_내용_폭에_비례해_나눈다()
 {
    const HEADER_HEIGHT: f32 = 33.0;
    const ROW_HEIGHT: f32 = 25.0;
    const CELL_EDGES: f32 = 17.0;
    const TEXT_LEFT: f32 = 9.0;
    const SHORT: &str = "7";
    const LONG: &str = "a much longer cell text";
    let output = show_sheet(
        vec![vec![Cell::Text(SHORT.into()), Cell::Text(LONG.into())]; 3],
        SCREEN,
    );
    let lines = filled(&output, CELL_LINE);
    let rows = axis(&lines, false);
    assert_eq!(
        rows,
        [0.0, 1.0, 2.0, 3.0].map(|row| HEADER_HEIGHT + row * ROW_HEIGHT)
    );
    let columns = axis(&lines, true);
    let short = text(&output, SHORT);
    let long = text(&output, LONG);
    let natural = [short, long].map(|cell| cell.width().ceil() + CELL_EDGES);
    let share = (SCREEN.x - PIXEL) / (natural[0] + natural[1]);
    assert_eq!(columns.len(), 3, "{columns:?}");
    assert_eq!(columns[0], 0.0);
    assert!(
        (columns[1] - natural[0] * share).abs() <= TOLERANCE,
        "{columns:?} {natural:?}"
    );
    assert_eq!(columns[2], SCREEN.x - PIXEL);
    assert_eq!(short.left(), columns[0] + TEXT_LEFT);
    assert_eq!(long.left(), columns[1] + TEXT_LEFT);
    assert_centered_lines(&output);
}

#[test]
fn 시트_표가_영역보다_넓으면_열은_내용_폭_그대로이고_가로로_스크롤한다() {
    const NARROW: Vec2 = vec2(250.0, 400.0);
    const CELL_EDGES: f32 = 17.0;
    const LONG: &str = "a much longer cell text";
    let output = show_sheet(vec![vec![Cell::Text(LONG.into()); 2]], NARROW);
    let columns = axis(&filled(&output, CELL_LINE), true);
    let width = text(&output, LONG).width().ceil() + CELL_EDGES;
    assert!(
        (columns[1] - columns[0] - width).abs() <= TOLERANCE,
        "{columns:?} {width}"
    );
}

fn pdf_appearance() -> preview_pdf_surface::Appearance {
    preview_pdf_surface::Appearance {
        background: Color32::BLACK,
        header: HEADER,
        border: LINE,
        foreground: FOREGROUND,
        muted: Color32::GRAY,
    }
}

#[test]
fn pdf와_hwp의_도구_줄은_원본처럼_단추_묶음을_줄_가운데에_두고_아래_선까지_37px이다() {
    const TOOLBAR_HEIGHT: f32 = 37.0;
    const PAGES: usize = 3;
    let locale = english();
    for (keys, is_pdf) in [
        (["preview.pdf.previousPage", "preview.pdf.zoomIn"], true),
        (["preview.hwp.previousPage", "preview.hwp.nextPage"], false),
    ] {
        let context = Context::default();
        let tab = TabId::new();
        let mut pdf = preview_pdf::Cache::default();
        let mut hwp = preview_hwp::Cache::default();
        if is_pdf {
            let request = pdf.begin(&tab, PATH, 64).unwrap();
            let raster = crate::preview::Raster {
                size: [1, 1],
                rgba: Color32::WHITE.to_array().to_vec(),
                animation: None,
            };
            pdf.accept(
                &context,
                request,
                Ok(preview_pdf::Page::new(PAGES, raster)),
                0,
            );
        } else {
            let request = hwp
                .begin(&tab, PATH, crate::preview::Display::natural(64))
                .unwrap();
            hwp.accept(
                &context,
                request,
                Ok(preview_hwp::Page::new(PAGES, None)),
                0,
            );
        }
        let mut output = egui::FullOutput::default();
        for _ in 0..2 {
            output = frame(&context, SCREEN, 0.0, Vec::new(), |ui| {
                if is_pdf {
                    preview_pdf_surface::show(
                        ui,
                        &mut pdf,
                        &tab,
                        PATH,
                        PATH,
                        &locale,
                        &pdf_appearance(),
                    );
                } else {
                    preview_hwp_surface::show(
                        ui,
                        &mut hwp,
                        &tab,
                        PATH,
                        PATH,
                        &locale,
                        &pdf_appearance(),
                    );
                }
            });
        }
        let bar = filled(&output, HEADER)[0];
        assert_eq!(
            bar,
            Rect::from_min_size(Pos2::ZERO, vec2(SCREEN.x, TOOLBAR_HEIGHT))
        );
        assert!(
            filled(&output, LINE).contains(&Rect::from_min_max(
                pos2(0.0, TOOLBAR_HEIGHT - PIXEL),
                pos2(SCREEN.x, TOOLBAR_HEIGHT)
            )),
            "{is_pdf}: {:?}",
            filled(&output, LINE)
        );
        let group = keys
            .map(|key| {
                let id = if is_pdf {
                    preview_pdf_surface::control_id(egui::ViewportId::ROOT, &tab, key)
                } else {
                    preview_hwp_surface::control_id(egui::ViewportId::ROOT, &tab, key)
                };
                context.read_response(id).unwrap().rect
            })
            .into_iter()
            .reduce(Rect::union)
            .unwrap();
        assert!(
            (group.center().x - bar.center().x).abs() <= TOLERANCE,
            "{is_pdf}: {group:?}"
        );
        assert_centered_lines(&output);
    }
}

fn show_status(
    context: &Context,
    failure: Option<&Failure>,
    name: &str,
    screen: Vec2,
    time: f64,
) -> egui::FullOutput {
    let locale = english();
    let tab = TabId::new();
    let mut output = egui::FullOutput::default();
    for _ in 0..2 {
        output = frame(context, screen, time, Vec::new(), |ui| {
            super::show(
                ui,
                &tab,
                failure,
                name,
                &locale,
                &status(),
                "preview.pdf.loadFailed",
            );
        });
    }
    output
}

fn spinner(output: &egui::FullOutput) -> Vec<Pos2> {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Mesh(mesh) => {
                Some(mesh.vertices.iter().map(|vertex| vertex.pos).collect())
            }
            _ => None,
        })
        .unwrap_or_default()
}

#[test]
fn 불러오는_중의_회전_표시는_원본_loader2_animate_spin처럼_길이가_같은_20px_그림이_1초에_한_바퀴_돈다()
 {
    const SPINNER_SIZE: f32 = 20.0;
    const QUARTER: f64 = 0.25;
    let context = Context::default();
    let start = spinner(&show_status(&context, None, PATH, SCREEN, 0.0));
    let quarter = spinner(&show_status(&context, None, PATH, SCREEN, QUARTER));
    let turned = spinner(&show_status(&context, None, PATH, SCREEN, 1.0));
    assert_eq!(start.len(), 4);
    let bounds = Rect::from_points(&start);
    assert!(
        (bounds.width() - SPINNER_SIZE).abs() <= TOLERANCE,
        "{bounds:?}"
    );
    let near = |left: &[Pos2], right: &[Pos2]| {
        left.iter()
            .zip(right)
            .all(|(left, right)| left.distance(*right) <= TOLERANCE)
    };
    assert!(near(&start, &turned));
    assert!(!near(&start, &quarter));
    assert!(near(&[start[1]], &[quarter[0]]) || near(&[start[2]], &[quarter[0]]));
    let output = show_status(&context, None, PATH, SCREEN, QUARTER);
    assert!(
        output
            .shapes
            .iter()
            .all(|clipped| !matches!(clipped.shape, egui::Shape::Path(_)))
    );
}

#[test]
fn 지원하지_않는_파일의_긴_이름은_원본_max_w_md와_p_4처럼_448px과_영역_안쪽_16px에서_줄인다() {
    const MAX_NAME_WIDTH: f32 = 448.0;
    const PADDING: f32 = 16.0;
    let name = format!("{}.bin", "long-file-name-".repeat(20));
    let failure = Failure::Read(AppError::Internal("synthetic".into()));
    for screen in [SCREEN, vec2(300.0, 400.0)] {
        let output = show_status(&Context::default(), Some(&failure), &name, screen, 0.0);
        let label = text(&output, &name);
        let limit = MAX_NAME_WIDTH.min(screen.x - PADDING * 2.0);
        assert!(label.width() <= limit, "{label:?} {limit}");
        assert!(label.width() > limit * 0.9, "{label:?} {limit}");
        assert!((label.center().x - screen.x / 2.0).abs() <= TOLERANCE);
    }
}

#[test]
fn 미리보기_안내와_빈_시트의_글은_원본_text_sm과_text_xs처럼_20px과_16px_줄_상자의_가운데다() {
    const ICON_TO_TEXT: f32 = 12.0;
    const LINE_HEIGHT: f32 = 20.0;
    const NAME_LINE_HEIGHT: f32 = 16.0;
    const NAME_GAP: f32 = 4.0;
    const BUTTON_HEIGHT: f32 = 32.0;
    const UNSUPPORTED_ICON: f32 = 40.0;
    const STATUS_ICON: f32 = 20.0;
    let locale = english();
    let message = |key| crate::presentation::message(&locale, key, &[]);
    let failure = Failure::Read(AppError::Internal("synthetic".into()));
    let output = show_status(&Context::default(), Some(&failure), PATH, SCREEN, 0.0);
    let label = text(&output, &message("preview.notSupported"));
    let name = text(&output, PATH);
    let block = UNSUPPORTED_ICON
        + ICON_TO_TEXT
        + LINE_HEIGHT
        + NAME_GAP
        + NAME_LINE_HEIGHT
        + ICON_TO_TEXT
        + BUTTON_HEIGHT;
    let top = (SCREEN.y - block) / 2.0 + UNSUPPORTED_ICON + ICON_TO_TEXT;
    assert_eq!(label.height(), LINE_HEIGHT);
    assert!((label.top() - top).abs() <= TOLERANCE, "{label:?} {top}");
    assert_eq!(name.height(), NAME_LINE_HEIGHT);
    assert_eq!(name.top() - label.bottom(), NAME_GAP);
    assert_centered_lines(&output);
    let output = show_sheet(Vec::new(), SCREEN);
    let label = text(&output, &message("preview.spreadsheet.emptySheet"));
    assert_eq!(label.height(), LINE_HEIGHT);
    assert_centered_lines(&output);
    let output = frame(&Context::default(), SCREEN, 0.0, Vec::new(), |ui| {
        super::show_empty(
            ui,
            &locale,
            &status(),
            taide_native_ui::lucide_icons::Lucide::FileWarning,
            "preview.hwp.noPages",
        );
    });
    let label = text(&output, &message("preview.hwp.noPages"));
    let top =
        (SCREEN.y - STATUS_ICON - ICON_TO_TEXT - LINE_HEIGHT) / 2.0 + STATUS_ICON + ICON_TO_TEXT;
    assert_eq!(label.height(), LINE_HEIGHT);
    assert!((label.top() - top).abs() <= TOLERANCE, "{label:?} {top}");
    assert_centered_lines(&output);
}

fn slides(tab: &TabId) -> crate::preview_presentation_cache::Cache {
    use crate::preview_presentation::{Outline, Slide};
    let mut cache = crate::preview_presentation_cache::Cache::default();
    let request = cache.begin(tab, PATH).unwrap();
    cache.accept(
        request,
        Ok(Outline {
            slides: vec![
                Slide {
                    index: 1,
                    paragraphs: vec!["paragraph".into()],
                },
                Slide {
                    index: 2,
                    paragraphs: Vec::new(),
                },
            ],
        }),
        0,
    );
    cache
}

fn presentation() -> preview_presentation_surface::Appearance {
    preview_presentation_surface::Appearance {
        status: status(),
        border: LINE,
        selected: SELECTED,
        hover: HOVER,
        warning: Color32::YELLOW,
    }
}

#[test]
fn 선택한_슬라이드도_원본의_hover_유틸리티_순서처럼_마우스를_올리면_hover_색이_된다() {
    let context = Context::default();
    let tab = TabId::new();
    let locale = english();
    let mut cache = slides(&tab);
    let appearance = presentation();
    let mut show = |events| {
        frame(&context, SCREEN, 0.0, events, |ui| {
            preview_presentation_surface::show(
                ui,
                &mut cache,
                &tab,
                PATH,
                PATH,
                &locale,
                &appearance,
            );
        })
    };
    show(Vec::new());
    let output = show(Vec::new());
    assert_centered_lines(&output);
    let id = preview_presentation_surface::slide_id(egui::ViewportId::ROOT, &tab, 1);
    let row = context.read_response(id).unwrap().rect;
    assert!(filled(&output, SELECTED).contains(&row));
    show(vec![Event::PointerMoved(row.center())]);
    let output = show(Vec::new());
    assert!(filled(&output, HOVER).contains(&row));
    assert!(!filled(&output, SELECTED).contains(&row));
}

fn outlines(output: &egui::FullOutput, area: Rect) -> Vec<egui::Stroke> {
    fn visit(shape: &egui::Shape, area: Rect, found: &mut Vec<egui::Stroke>) {
        match shape {
            egui::Shape::Vec(shapes) => {
                shapes.iter().for_each(|shape| visit(shape, area, found));
            }
            egui::Shape::Rect(rect) if rect.rect == area && rect.stroke.width > 0.0 => {
                found.push(rect.stroke);
            }
            _ => {}
        }
    }
    let mut found = Vec::new();
    for clipped in &output.shapes {
        visit(&clipped.shape, area, &mut found);
    }
    found
}

fn assert_only_keyboard_focus_is_outlined(
    context: &Context,
    id: egui::Id,
    mut show: impl FnMut(Vec<Event>) -> egui::FullOutput,
) {
    show(Vec::new());
    show(Vec::new());
    let area = context.read_response(id).unwrap().rect;
    show(vec![Event::PointerMoved(area.center())]);
    for pressed in [true, false] {
        show(vec![Event::PointerButton {
            pos: area.center(),
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }]);
    }
    assert_eq!(outlines(&show(Vec::new()), area), []);
    context.memory_mut(|memory| memory.request_focus(id));
    let output = show(Vec::new());
    assert!(context.read_response(id).unwrap().has_focus());
    assert_eq!(outlines(&output, area), []);
    let output = show(vec![Event::Key {
        key: egui::Key::F1,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }]);
    let ring = taide_native_ui::ui_tokens::Tokens::resolve(context).ring;
    assert_eq!(outlines(&output, area), [egui::Stroke::new(PIXEL, ring)]);
}

#[test]
fn 시트_탭과_슬라이드_행은_원본_button처럼_키보드_초점에만_테두리를_그린다() {
    let locale = english();
    let tab = TabId::new();

    let context = Context::default();
    let mut sheets = crate::preview_spreadsheet_cache::Cache::default();
    let request = sheets.begin(&tab, PATH).unwrap();
    sheets.accept(
        request,
        Ok(Workbook {
            sheets: ["Sheet1", "Sheet2"]
                .map(|name| Sheet {
                    name: name.into(),
                    total_row_count: 1,
                    rows: vec![vec![Cell::Text("cell".into())]],
                    truncated: false,
                })
                .into(),
        }),
        0,
    );
    let id = preview_spreadsheet_surface::sheet_id(egui::ViewportId::ROOT, &tab, 1);
    assert_only_keyboard_focus_is_outlined(&context, id, |events| {
        frame(&context, SCREEN, 0.0, events, |ui| {
            preview_spreadsheet_surface::show(
                ui,
                &mut sheets,
                &tab,
                PATH,
                PATH,
                &locale,
                &spreadsheet(),
            );
        })
    });

    let context = Context::default();
    let mut outline = slides(&tab);
    let id = preview_presentation_surface::slide_id(egui::ViewportId::ROOT, &tab, 1);
    assert_only_keyboard_focus_is_outlined(&context, id, |events| {
        frame(&context, SCREEN, 0.0, events, |ui| {
            preview_presentation_surface::show(
                ui,
                &mut outline,
                &tab,
                PATH,
                PATH,
                &locale,
                &presentation(),
            );
        })
    });
}
