use taide_native_terminal::Rgb;
use taide_native_ui::terminal_surface::StatusColors;

use super::*;

const COLUMNS: u16 = 12;
const ROWS: u16 = 4;
const HISTORY: usize = 8;
const FONT_SIZE: f32 = 13.0;
const CELL: egui::Vec2 = vec2(8.0, 16.0);
const RETINA_CELL: egui::Vec2 = vec2(7.5, 15.5);
const SCREEN: egui::Vec2 = vec2(160.0, 80.0);
const RETINA: f32 = 2.0;
const FOREGROUND: Rgb = Rgb {
    r: 240,
    g: 241,
    b: 242,
};
const BACKGROUND: Rgb = Rgb { r: 9, g: 10, b: 11 };
const CURSOR: Rgb = Rgb {
    r: 250,
    g: 120,
    b: 30,
};
const SELECTION: Color32 = Color32::from_rgb(88, 91, 112);
const ADDED_LINE: Rgb = Rgb {
    r: 20,
    g: 80,
    b: 40,
};
const SELECTION_MIX: f32 = 128.0 / 255.0;
const TOLERANCE: f32 = 0.001;

fn appearance() -> Appearance {
    Appearance {
        command_colors: Default::default(),
        font: FontId::monospace(FONT_SIZE),
        ansi: [Rgb { r: 1, g: 2, b: 3 }; ANSI_COUNT],
        foreground: FOREGROUND,
        background: BACKGROUND,
        cursor: CURSOR,
        selection: SELECTION,
        status: StatusColors {
            failed: Color32::RED,
            exited: Color32::GRAY,
        },
    }
}

fn core(output: &str) -> TerminalCore {
    let mut core = TerminalCore::new(
        Size {
            columns: COLUMNS,
            rows: ROWS,
        },
        HISTORY,
        Default::default(),
    )
    .unwrap();
    core.advance(output.as_bytes()).unwrap();
    core
}

fn context(pixels_per_point: f32) -> egui::Context {
    let context = egui::Context::default();
    context.set_pixels_per_point(pixels_per_point);
    context
}

struct Painted {
    images: HashMap<egui::TextureId, egui::ColorImage>,
    shapes: Vec<egui::Shape>,
    origin: egui::Pos2,
    cell: egui::Vec2,
}

impl Painted {
    fn cell(&self, column: usize, row: usize) -> Rect {
        Rect::from_min_size(
            self.origin + vec2(column as f32 * self.cell.x, row as f32 * self.cell.y),
            self.cell,
        )
    }

    fn fills(&self, wanted: Rect) -> Vec<Color32> {
        self.shapes
            .iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(rect)
                    if (rect.rect.min - wanted.min).length() < TOLERANCE
                        && (rect.rect.max - wanted.max).length() < TOLERANCE =>
                {
                    Some(rect.fill)
                }
                _ => None,
            })
            .collect()
    }

    fn rects(&self, color: Color32) -> Vec<Rect> {
        self.shapes
            .iter()
            .filter_map(|shape| match shape {
                egui::Shape::Rect(rect) if rect.fill == color => Some(rect.rect),
                _ => None,
            })
            .collect()
    }

    fn text_colors(&self, text: &str) -> Vec<Color32> {
        self.shapes
            .iter()
            .filter_map(|shape| match shape {
                egui::Shape::Text(shape) if shape.galley.text() == text => {
                    Some(shape.fallback_color)
                }
                _ => None,
            })
            .collect()
    }

    fn dashes(&self, column: usize, row: usize) -> Vec<(f32, f32)> {
        let cell = self.cell(column, row);
        let bounds = cell.expand(TOLERANCE);
        self.shapes
            .iter()
            .filter_map(|shape| match shape {
                egui::Shape::LineSegment { points, .. }
                    if points.iter().all(|point| bounds.contains(*point)) =>
                {
                    Some((points[0].x - cell.left(), points[1].x - cell.left()))
                }
                _ => None,
            })
            .collect()
    }
}

fn flatten(shape: egui::Shape, shapes: &mut Vec<egui::Shape>) {
    match shape {
        egui::Shape::Vec(inner) => {
            for shape in inner {
                flatten(shape, shapes);
            }
        }
        shape => shapes.push(shape),
    }
}

fn painted(
    context: &egui::Context,
    core: &TerminalCore,
    view: &mut View,
    cell: egui::Vec2,
    focused: bool,
) -> Painted {
    let mut origin = pos2(0.0, 0.0);
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), SCREEN)),
            ..Default::default()
        },
        |ui| {
            let rect = ui.available_rect_before_wrap();
            origin = rect.min;
            paint(ui, rect, cell, core, view, &appearance(), focused).unwrap();
        },
    );
    let images = output
        .textures_delta
        .set
        .iter()
        .filter(|(id, _)| **id != egui::TextureId::default())
        .filter_map(|(id, deltas)| {
            let egui::ImageData::Color(image) = &deltas.last()?.image;
            Some((*id, image.as_ref().clone()))
        })
        .collect();
    output.textures_delta.clear();
    let mut shapes = Vec::new();
    for clipped in output.shapes {
        flatten(clipped.shape, &mut shapes);
    }
    Painted {
        images,
        shapes,
        origin,
        cell,
    }
}

fn mixed(color: Rgb, selection: Color32) -> Color32 {
    let mix = |from: u8, to: u8| {
        (f32::from(from) + ((f32::from(to) - f32::from(from)) * SELECTION_MIX).round()) as u8
    };
    Color32::from_rgb(
        mix(color.r, selection.r()),
        mix(color.g, selection.g()),
        mix(color.b, selection.b()),
    )
}

#[test]
fn 선택한_칸은_배경색이나_반전이_있으면_선택색을_반만_섞고_기본_배경은_선택색으로_칠하며_흐린_글자를_되돌린다()
 {
    let core = core("\x1b[48;2;20;80;40mA\x1b[0m\x1b[7mB\x1b[0mC\x1b[2mD\x1b[0mE");
    let mut selection = Selection::new(
        SelectionType::Simple,
        Point::new(Line(0), Column(0)),
        Side::Left,
    );
    selection.update(Point::new(Line(0), Column(3)), Side::Right);
    let mut view = View {
        selection: Some(selection),
        ..Default::default()
    };
    let painted = painted(&context(1.0), &core, &mut view, CELL, true);
    let top = |column: usize| *painted.fills(painted.cell(column, 0)).last().unwrap();
    assert_eq!(top(0), mixed(ADDED_LINE, SELECTION));
    assert_eq!(top(1), mixed(FOREGROUND, SELECTION));
    assert_eq!(painted.text_colors("B"), [color32(BACKGROUND)]);
    assert_eq!(top(2), SELECTION);
    assert_eq!(top(3), SELECTION);
    assert_eq!(painted.text_colors("D"), [color32(FOREGROUND)]);
    assert_eq!(top(4), color32(BACKGROUND));
}

#[test]
fn osc8_링크_글자는_마우스를_올리지_않아도_xterm처럼_점선_밑줄을_그린다() {
    const DASHES: [(f32, f32); 2] = [(0.0, 4.5), (6.5, 7.5)];
    let core =
        core("\x1b]8;;https://example.com/\x1b\\L\x1b[4mU\x1b[0m\x1b]8;;\x1b\\P\x1b[4mS\x1b[0m");
    let painted = painted(
        &context(RETINA),
        &core,
        &mut View::default(),
        RETINA_CELL,
        true,
    );
    assert_eq!(painted.dashes(0, 0), DASHES);
    assert_eq!(painted.dashes(1, 0), DASHES);
    assert!(painted.dashes(2, 0).is_empty());
    assert_eq!(painted.dashes(3, 0), [(0.0, RETINA_CELL.x)]);
}

#[test]
fn 막대와_밑줄_커서는_xterm처럼_칸_안쪽_1px이고_넓은_글자에서는_밑줄과_빈_사각형이_두_칸을_덮는다()
{
    let cursor = color32(CURSOR);
    for (output, focused, columns, edge) in [
        ("\x1b[6 q", true, 1.0, vec2(CURSOR_WIDTH, RETINA_CELL.y)),
        ("\x1b[4 q", true, 1.0, vec2(RETINA_CELL.x, CURSOR_WIDTH)),
        ("한\r\x1b[6 q", true, 1.0, vec2(CURSOR_WIDTH, RETINA_CELL.y)),
        (
            "한\r\x1b[4 q",
            true,
            2.0,
            vec2(RETINA_CELL.x * 2.0, CURSOR_WIDTH),
        ),
        ("한\r\x1b[2 q", true, 2.0, RETINA_CELL * vec2(2.0, 1.0)),
    ] {
        let core = core(output);
        let painted = painted(
            &context(RETINA),
            &core,
            &mut View::default(),
            RETINA_CELL,
            focused,
        );
        let cell = painted.cell(0, 0);
        let area = Rect::from_min_size(cell.min, vec2(cell.width() * columns, cell.height()));
        let drawn = painted.rects(cursor);
        assert_eq!(drawn.len(), 1, "{output:?}");
        assert_eq!(drawn[0].size(), edge, "{output:?}");
        assert!(area.contains_rect(drawn[0]), "{output:?} {drawn:?}");
        assert!(
            drawn[0].left_bottom() == area.left_bottom(),
            "{output:?} {drawn:?}"
        );
    }
    let core = core("한\r");
    let mut view = View::default();
    painted(&context(RETINA), &core, &mut view, RETINA_CELL, true);
    let blurred = painted(&context(RETINA), &core, &mut view, RETINA_CELL, false);
    let outline = blurred
        .shapes
        .iter()
        .find_map(|shape| match shape {
            egui::Shape::Rect(rect) if rect.stroke.color == cursor => Some(rect.rect),
            _ => None,
        })
        .unwrap();
    assert_eq!(
        outline,
        Rect::from_min_size(blurred.cell(0, 0).min, RETINA_CELL * vec2(2.0, 1.0))
    );
}

#[test]
fn 커서는_xterm처럼_처음_포커스하거나_화면_버퍼가_바뀌기_전에는_보이지_않는다() {
    let cursor = color32(CURSOR);
    let has_cursor = |painted: &Painted| {
        painted.shapes.iter().any(|shape| {
            matches!(shape, egui::Shape::Rect(rect) if rect.fill == cursor || rect.stroke.color == cursor)
        })
    };
    let context = context(1.0);
    let mut core = core("prompt");
    let mut view = View::default();
    assert!(!has_cursor(&painted(
        &context, &core, &mut view, CELL, false
    )));
    assert!(has_cursor(&painted(&context, &core, &mut view, CELL, true)));
    assert!(has_cursor(&painted(
        &context, &core, &mut view, CELL, false
    )));
    let mut untouched = View::default();
    core.advance(b"\x1b[?1049h").unwrap();
    assert!(has_cursor(&painted(
        &context,
        &core,
        &mut untouched,
        CELL,
        false
    )));
}

fn box_quads(painted: &Painted) -> Vec<(egui::TextureId, Rect, Color32)> {
    const QUAD: usize = 4;
    painted
        .shapes
        .iter()
        .filter_map(|shape| match shape {
            egui::Shape::Mesh(mesh) => Some(mesh),
            _ => None,
        })
        .flat_map(|mesh| {
            mesh.vertices.chunks(QUAD).map(|quad| {
                (
                    mesh.texture_id,
                    quad.iter().fold(Rect::NOTHING, |all, vertex| {
                        all | Rect::from_min_max(vertex.pos, vertex.pos)
                    }),
                    quad[0].color,
                )
            })
        })
        .collect()
}

#[test]
fn 상자_글자는_글꼴_대신_칸을_가득_채우는_도형으로_그려_이웃_칸과_이어지고_한번만_만든다() {
    let context = context(RETINA);
    let core = core("──│█\r\n   │█");
    let mut view = View::default();
    let first = painted(&context, &core, &mut view, RETINA_CELL, true);
    for glyph in ["─", "│", "█"] {
        assert!(first.text_colors(glyph).is_empty(), "{glyph}");
    }
    let quads = box_quads(&first);
    let at = |column: usize, row: usize| {
        *quads
            .iter()
            .find(|(_, rect, _)| {
                (rect.min - first.cell(column, row).min).length() < TOLERANCE
                    && (rect.max - first.cell(column, row).max).length() < TOLERANCE
            })
            .unwrap_or_else(|| panic!("{column} {row} {quads:?}"))
    };
    let [horizontal, vertical, full] = [at(0, 0), at(2, 0), at(3, 0)];
    assert_eq!(horizontal.0, at(1, 0).0);
    assert_eq!(vertical.0, at(3, 1).0);
    assert_eq!(full.0, at(4, 1).0);
    assert_eq!(horizontal.2, color32(FOREGROUND));
    let image = &first.images[&horizontal.0];
    let [width, height] = image.size;
    assert_eq!([width, height], [15, 31]);
    let solid_rows = (0..height)
        .filter(|row| (0..width).all(|column| image[(column, *row)] == Color32::WHITE))
        .collect::<Vec<_>>();
    assert_eq!(solid_rows, [15, 16]);
    assert_eq!(
        image
            .pixels
            .iter()
            .filter(|pixel| **pixel != Color32::TRANSPARENT)
            .count(),
        solid_rows.len() * width
    );
    let image = &first.images[&vertical.0];
    assert!((0..height).all(|row| {
        (0..width)
            .filter(|column| image[(*column, row)] == Color32::WHITE)
            .eq([7, 8])
    }));
    assert!(
        first.images[&full.0]
            .pixels
            .iter()
            .all(|pixel| *pixel == Color32::WHITE)
    );
    let second = painted(&context, &core, &mut view, RETINA_CELL, true);
    assert!(second.images.is_empty());
    assert_eq!(box_quads(&second), quads);
}

#[test]
fn 선택한_상자_글자는_xterm처럼_글자색에도_선택색을_반_섞고_블록_커서_안에서는_배경색으로_그린다() {
    let core = core("\x1b[2 q\x1b[31m─\x1b[0;7m█\x1b[0m─\r");
    let mut selection = Selection::new(
        SelectionType::Simple,
        Point::new(Line(0), Column(1)),
        Side::Left,
    );
    selection.update(Point::new(Line(0), Column(2)), Side::Right);
    let mut view = View {
        selection: Some(selection),
        ..Default::default()
    };
    let painted = painted(&context(1.0), &core, &mut view, CELL, true);
    let color = |column: usize| {
        box_quads(&painted)
            .into_iter()
            .filter(|(_, rect, _)| *rect == painted.cell(column, 0))
            .map(|(_, _, color)| color)
            .next_back()
            .unwrap()
    };
    assert_eq!(color(0), color32(BACKGROUND));
    assert_eq!(color(1), SELECTION);
    assert_eq!(color(2), mixed(FOREGROUND, SELECTION));
}

#[test]
fn 상자_글자로_가득한_화면은_글자마다_칸_수만큼의_사각형만_쓴다() {
    let row = "─│╭█".repeat(usize::from(COLUMNS) / 4);
    let core = core(&vec![row; usize::from(ROWS)].join("\r\n"));
    let painted = painted(&context(1.0), &core, &mut View::default(), CELL, false);
    let meshes = painted
        .shapes
        .iter()
        .filter(|shape| matches!(shape, egui::Shape::Mesh(_)))
        .count();
    assert_eq!(meshes, 4);
    assert_eq!(
        box_quads(&painted).len(),
        usize::from(COLUMNS) * usize::from(ROWS)
    );
}

#[cfg(target_os = "macos")]
#[test]
fn 글자의_baseline은_xterm처럼_칸_아래에서_글꼴의_descent만큼_위이고_대체_글꼴의_한글과_조합중_글자도_같은_자리다()
 {
    let families = crate::editor_fonts::Families {
        terminal: crate::terminal_fonts::Requested::Default,
        editor: crate::terminal_fonts::Requested::Default,
        language: taide_model::settings::DEFAULT_LANGUAGE.into(),
    };
    let fonts = crate::terminal_fonts::load(&families).unwrap().definitions;
    for (scale, cell, baseline) in [
        (1.0, vec2(8.0, 16.0), 13.0),
        (RETINA, vec2(7.5, 15.5), 12.5),
    ] {
        let context = context(scale);
        context.set_fonts(fonts.clone());
        let mut appearance = appearance();
        appearance.font.family = crate::terminal_fonts::family();
        let core = core("M한");
        let mut view = View {
            preedit: "하".into(),
            ..Default::default()
        };
        for _ in 0..2 {
            let mut origin = pos2(0.0, 0.0);
            let mut output = context.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), SCREEN)),
                    ..Default::default()
                },
                |ui| {
                    let rect = ui.available_rect_before_wrap();
                    origin = rect.min;
                    paint(ui, rect, cell, &core, &mut view, &appearance, true).unwrap();
                },
            );
            output.textures_delta.clear();
            for wanted in ["M", "한", "하"] {
                let text = output
                    .shapes
                    .iter()
                    .find_map(|clipped| match &clipped.shape {
                        egui::Shape::Text(text) if text.galley.text() == wanted => Some(text),
                        _ => None,
                    })
                    .unwrap();
                let row = &text.galley.rows[0];
                let glyph = &row.glyphs[0];
                let drawn = text.pos.y + row.pos.y + (glyph.pos.y * scale).round() / scale;
                assert!(
                    (drawn - origin.y - baseline).abs() < TOLERANCE,
                    "{scale} {wanted} {drawn} {baseline}"
                );
            }
        }
    }
}
