use egui::{FullOutput, RawInput, RichText, Shape, TextFormat, pos2, vec2};

use super::*;

const SCREEN: Vec2 = vec2(400.0, 300.0);
const SCALES: [f32; 2] = [1.0, 2.0];
const TOP: f32 = 20.0;
const LEFT: f32 = 10.0;
const TEXT: &str = "Horizontal";
const NAME: &str = "Synthetic name";
const PRECISION: f32 = 0.01;
/// Text sits on whole pixels, so its content area may miss the middle by half a pixel.
pub(crate) const HALF_PIXEL: f32 = 0.5 + PRECISION;
const ORIGINAL_LINES: [(f32, f32); 7] = [
    (18.0, 28.0),
    (18.0, 18.0),
    (14.0, 20.0),
    (13.0, 19.5),
    (12.0, 16.0),
    (11.0, 16.5),
    (10.0, 15.0),
];

/// The content area of the painted text `value`, for the tests of the components that draw it.
pub(crate) fn painted(output: &FullOutput, value: &str) -> Rect {
    fn find(shape: &Shape, value: &str) -> Option<Rect> {
        match shape {
            Shape::Text(text) if text.galley.text() == value => Some(content_area(text)),
            Shape::Vec(shapes) => shapes.iter().find_map(|shape| find(shape, value)),
            _ => None,
        }
    }
    output
        .shapes
        .iter()
        .find_map(|clipped| find(&clipped.shape, value))
        .unwrap_or_else(|| panic!("no painted {value:?}"))
}

fn run(scale: f32, mut show: impl FnMut(&mut Ui)) -> FullOutput {
    let context = egui::Context::default();
    context.enable_accesskit();
    context.set_pixels_per_point(scale);
    let mut last = None;
    for _ in 0..2 {
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
                ..Default::default()
            },
            &mut show,
        );
        output.textures_delta.clear();
        last = Some(output);
    }
    last.unwrap()
}

fn galley(ui: &Ui, text: &str, (size, line_height): (f32, Option<f32>), width: f32) -> Arc<Galley> {
    let mut job = LayoutJob::single_section(
        text.to_owned(),
        TextFormat {
            font_id: FontId::proportional(size),
            line_height,
            color: Color32::WHITE,
            ..Default::default()
        },
    );
    job.wrap.max_width = width;
    ui.fonts_mut(|fonts| fonts.layout_job(job))
}

#[test]
fn paint는_모든_줄_높이의_글을_css처럼_줄_상자_세로_가운데에_그린다() {
    for scale in SCALES {
        for (size, line_height) in ORIGINAL_LINES {
            let output = run(scale, |ui| {
                let galley = galley(ui, TEXT, (size, Some(line_height)), f32::INFINITY);
                paint(ui.painter(), pos2(LEFT, TOP), galley, Color32::WHITE);
            });
            let center = painted(&output, TEXT).center().y;
            assert!(
                (center - TOP - line_height / 2.0).abs() <= HALF_PIXEL / scale,
                "{size}/{line_height} at {scale}: {center}"
            );
        }
    }
}

#[test]
fn centered는_줄과_크기와_커서_자리를_그대로_두고_글자만_줄_상자_가운데로_옮기며_두번_옮기지_않는다()
 {
    for scale in SCALES {
        for (size, line_height) in ORIGINAL_LINES {
            run(scale, |ui| {
                let laid_out = galley(ui, TEXT, (size, Some(line_height)), f32::INFINITY);
                let moved = centered(Arc::clone(&laid_out));
                assert_eq!(moved.rect, laid_out.rect);
                assert_eq!(moved.rows[0].rect(), laid_out.rows[0].rect());
                assert_eq!(
                    moved.pos_from_cursor(moved.end()),
                    laid_out.pos_from_cursor(laid_out.end())
                );
                let text = TextShape::new(pos2(LEFT, TOP), Arc::clone(&moved), Color32::WHITE);
                let center = content_area(&text).center().y;
                assert!(
                    (center - TOP - line_height / 2.0).abs() <= HALF_PIXEL / scale,
                    "{size}/{line_height} at {scale}: {center}"
                );
                assert_eq!(centered(Arc::clone(&moved)), moved);
            });
        }
    }
}

#[test]
fn 줄_높이가_없는_글과_빈_글은_움직이지_않는다() {
    run(1.0, |ui| {
        let natural = galley(ui, TEXT, (14.0, None), f32::INFINITY);
        assert_eq!(centered(Arc::clone(&natural)), natural);
        let empty = galley(ui, "", (14.0, Some(20.0)), f32::INFINITY);
        assert_eq!(centered(Arc::clone(&empty)), empty);
    });
}

#[test]
fn label은_줄_수_곱하기_줄_높이를_차지하고_각_줄의_글을_줄_상자_가운데에_그린다() {
    const WRAPPED: &str = "first second";
    const WRAP_WIDTH: f32 = 50.0;
    for scale in SCALES {
        for (text, lines) in [(TEXT, 1.0), (WRAPPED, 2.0)] {
            let mut rect = Rect::NOTHING;
            let output = run(scale, |ui| {
                ui.scope(|ui| {
                    if lines > 1.0 {
                        ui.set_max_width(WRAP_WIDTH);
                    }
                    let text = RichText::new(text).size(14.0).line_height(Some(20.0));
                    let label = Label::new(text);
                    rect = ui
                        .add(if lines > 1.0 {
                            label.wrap()
                        } else {
                            label.extend()
                        })
                        .rect;
                });
            });
            assert!((rect.height() - lines * 20.0).abs() < PRECISION, "{rect:?}");
            let area = painted(&output, text);
            assert!(
                (area.center().y - rect.center().y).abs() <= HALF_PIXEL / scale,
                "{text} at {scale}: {area:?} in {rect:?}"
            );
        }
    }
}

#[test]
fn label은_줄임표와_접근성_이름과_누름을_egui_label처럼_처리한다() {
    let mut clicked = false;
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut rect = Rect::NOTHING;
    let mut id = egui::Id::NULL;
    let mut elided = false;
    let mut last = None;
    let press = |position: Pos2, pressed: bool| {
        vec![
            egui::Event::PointerMoved(position),
            egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            },
        ]
    };
    for step in 0..4 {
        let events = match step {
            1 => press(rect.center(), true),
            2 => press(rect.center(), false),
            _ => Vec::new(),
        };
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
                events,
                ..Default::default()
            },
            |ui| {
                ui.set_max_width(30.0);
                let response = ui.add(
                    Label::new(RichText::new(TEXT).size(14.0).line_height(Some(20.0)))
                        .truncate()
                        .show_tooltip_when_elided(false)
                        .selectable(false)
                        .sense(Sense::click())
                        .name(NAME),
                );
                (rect, id) = (response.rect, response.id);
                clicked |= response.clicked();
            },
        );
        output.textures_delta.clear();
        elided = output
            .shapes
            .iter()
            .any(|clipped| matches!(&clipped.shape, Shape::Text(text) if text.galley.elided));
        last = Some(output);
    }
    assert!(clicked && elided);
    assert_eq!(rect.height(), 20.0);
    let nodes = last
        .unwrap()
        .platform_output
        .accesskit_update
        .unwrap()
        .nodes;
    let (_, node) = nodes
        .iter()
        .find(|(node, _)| *node == id.accesskit_id())
        .unwrap();
    assert_eq!(node.value().or(node.label()), Some(NAME));
}

#[test]
fn 한_줄_입력의_글과_안내_글은_같은_줄_상자_가운데이고_커서는_빈칸에서도_글꼴_높이만_차지한다() {
    const HINT: &str = "Synthetic placeholder";
    const NARROW: f32 = 40.0;
    for scale in SCALES {
        run(scale, |ui| {
            for (size, line_height) in [(14.0, 20.0), (12.0, 16.0)] {
                let line = InputLine {
                    font: FontId::proportional(size),
                    line_height,
                    color: Color32::WHITE,
                    align: Align::Min,
                };
                let typed = line.text(ui, TEXT.to_owned());
                let empty = line.text(ui, String::new());
                let WidgetText::Galley(hint) =
                    line.placeholder(ui, HINT, Color32::GRAY, f32::INFINITY)
                else {
                    panic!("a laid out placeholder");
                };
                let center = |galley: &Arc<Galley>| {
                    let text = TextShape::new(pos2(LEFT, TOP), Arc::clone(galley), Color32::WHITE);
                    content_area(&text).center().y - TOP
                };
                for galley in [&typed, &hint] {
                    assert_eq!(galley.size().y, line_height);
                    assert!((center(galley) - line_height / 2.0).abs() <= HALF_PIXEL / scale);
                }
                assert!((center(&typed) - center(&hint)).abs() < PRECISION);
                let [typed_caret, empty_caret] =
                    [&typed, &empty].map(|galley| galley.pos_from_cursor(galley.end()));
                assert_eq!(typed_caret.y_range(), empty_caret.y_range());
                let glyph = typed.rows[0].glyphs[0];
                let font = FontBox::new(&glyph);
                assert_eq!(typed_caret.height(), font.ascent + font.descent);
                assert!((typed_caret.center().y - line_height / 2.0).abs() <= HALF_PIXEL / scale);
                let WidgetText::Galley(elided) = line.placeholder(ui, HINT, Color32::GRAY, NARROW)
                else {
                    panic!("a laid out placeholder");
                };
                assert!(elided.elided && elided.size().x <= NARROW);
                assert_eq!(elided.text(), HINT);
            }
        });
    }
}
