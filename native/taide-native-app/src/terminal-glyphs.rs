use std::collections::{BTreeMap, HashMap};
use std::sync::{Arc, Mutex, PoisonError};

use eframe::egui::{
    self, Color32, ColorImage, Mesh, Pos2, Rect, Shape, TextureHandle, TextureOptions, Vec2, pos2,
};
use resvg::tiny_skia::{self, FillRule, Paint, Path, PathBuilder, Pixmap, Stroke, Transform};

const HEAVY_LINES: f32 = 3.0;
const LIGHT: u16 = 1;
const HEAVY: u16 = 2;
const DOUBLE_GAP: f32 = 0.15;
const MITER_LIMIT: f32 = 10.0;
const EIGHTHS: f32 = 8.0;
const VECTOR_LINE_DIVISOR: f32 = 12.0;
const HALF: f32 = 0.5;
const RETAINED_SHEETS: usize = 4;
const SHEETS: &str = "native-terminal-glyphs";
const FULL_UV: Rect = Rect {
    min: pos2(0.0, 0.0),
    max: pos2(1.0, 1.0),
};

const ARMS: [(char, u16); 80] = [
    ('─', 0x0101),
    ('━', 0x0202),
    ('│', 0x1010),
    ('┃', 0x2020),
    ('┌', 0x0110),
    ('┍', 0x0210),
    ('┎', 0x0120),
    ('┏', 0x0220),
    ('┐', 0x0011),
    ('┑', 0x0012),
    ('┒', 0x0021),
    ('┓', 0x0022),
    ('└', 0x1100),
    ('┕', 0x1200),
    ('┖', 0x2100),
    ('┗', 0x2200),
    ('┘', 0x1001),
    ('┙', 0x1002),
    ('┚', 0x2001),
    ('┛', 0x2002),
    ('├', 0x1110),
    ('┝', 0x1210),
    ('┞', 0x2110),
    ('┟', 0x1120),
    ('┠', 0x2120),
    ('┡', 0x2210),
    ('┢', 0x1220),
    ('┣', 0x2220),
    ('┤', 0x1011),
    ('┥', 0x1012),
    ('┦', 0x2011),
    ('┧', 0x1021),
    ('┨', 0x2021),
    ('┩', 0x2012),
    ('┪', 0x1022),
    ('┫', 0x2022),
    ('┬', 0x0111),
    ('┭', 0x0112),
    ('┮', 0x0211),
    ('┯', 0x0212),
    ('┰', 0x0121),
    ('┱', 0x0122),
    ('┲', 0x0221),
    ('┳', 0x0222),
    ('┴', 0x1101),
    ('┵', 0x1102),
    ('┶', 0x1201),
    ('┷', 0x1202),
    ('┸', 0x2101),
    ('┹', 0x2102),
    ('┺', 0x2201),
    ('┻', 0x2202),
    ('┼', 0x1111),
    ('┽', 0x1112),
    ('┾', 0x1211),
    ('┿', 0x1212),
    ('╀', 0x2111),
    ('╁', 0x1121),
    ('╂', 0x2121),
    ('╃', 0x2112),
    ('╄', 0x2211),
    ('╅', 0x1122),
    ('╆', 0x1221),
    ('╇', 0x2212),
    ('╈', 0x1222),
    ('╉', 0x2122),
    ('╊', 0x2221),
    ('╋', 0x2222),
    ('╴', 0x0001),
    ('╵', 0x1000),
    ('╶', 0x0100),
    ('╷', 0x0010),
    ('╸', 0x0002),
    ('╹', 0x2000),
    ('╺', 0x0200),
    ('╻', 0x0020),
    ('╼', 0x0201),
    ('╽', 0x1020),
    ('╾', 0x0102),
    ('╿', 0x2010),
];

const DOUBLES: [(char, &str); 29] = [
    ('═', "0141 0343"),
    ('║', "1014 3034"),
    ('╒', "242141 2343"),
    ('╓', "141242 3234"),
    ('╔', "411114 433334"),
    ('╕', "012124 0323"),
    ('╖', "343202 1214"),
    ('╗', "031314 013134"),
    ('╘', "202343 2141"),
    ('╙', "421210 3230"),
    ('╚', "413130 431310"),
    ('╛', "032320 0121"),
    ('╜', "023230 1210"),
    ('╝', "011110 033330"),
    ('╞', "2024 2141 2343"),
    ('╟', "1014 3034 3242"),
    ('╠', "1014 433334 413130"),
    ('╡', "2024 0121 0323"),
    ('╢', "0212 1014 3034"),
    ('╣', "3034 031314 011110"),
    ('╤', "0141 0343 2324"),
    ('╥', "0242 1214 3234"),
    ('╦', "0141 031314 433334"),
    ('╧', "2021 0141 0343"),
    ('╨', "0242 1210 3230"),
    ('╩', "0343 011110 413130"),
    ('╪', "2024 0141 0343"),
    ('╫', "0242 1014 3034"),
    ('╬', "031314 433334 011110 413130"),
];

const TWO_DASHES: &[[f32; 2]] = &[[0.1, 0.4], [0.6, 0.9]];
const THREE_DASHES: &[[f32; 2]] = &[[0.0667, 0.2667], [0.4, 0.6], [0.7333, 0.9333]];
const FOUR_DASHES: &[[f32; 2]] = &[[0.05, 0.2], [0.3, 0.45], [0.55, 0.7], [0.8, 0.95]];
const FOUR_DASHES_DOWN: &[[f32; 2]] = &[[0.05, 0.2], [0.3, 0.55], [0.7, 0.95]];

struct Dashes {
    glyph: char,
    is_heavy: bool,
    is_vertical: bool,
    spans: &'static [[f32; 2]],
}

const fn dashes(
    glyph: char,
    is_heavy: bool,
    is_vertical: bool,
    spans: &'static [[f32; 2]],
) -> Dashes {
    Dashes {
        glyph,
        is_heavy,
        is_vertical,
        spans,
    }
}

const DASHED: [Dashes; 12] = [
    dashes('┄', false, false, THREE_DASHES),
    dashes('┅', true, false, THREE_DASHES),
    dashes('┆', false, true, THREE_DASHES),
    dashes('┇', true, true, THREE_DASHES),
    dashes('┈', false, false, FOUR_DASHES),
    dashes('┉', true, false, FOUR_DASHES),
    dashes('┊', false, true, FOUR_DASHES_DOWN),
    dashes('┋', true, true, FOUR_DASHES_DOWN),
    dashes('╌', false, false, TWO_DASHES),
    dashes('╍', true, false, TWO_DASHES),
    dashes('╎', false, true, TWO_DASHES),
    dashes('╏', true, true, TWO_DASHES),
];

const CURVES: [(char, bool, bool); 4] = [
    ('╭', true, true),
    ('╮', false, true),
    ('╯', false, false),
    ('╰', true, false),
];

const DIAGONALS: [(char, bool, bool); 3] =
    [('╱', true, false), ('╲', false, true), ('╳', true, true)];

const BLOCKS: [(char, &[[u8; 4]]); 60] = [
    ('▀', &[[0, 0, 8, 4]]),
    ('▁', &[[0, 7, 8, 1]]),
    ('▂', &[[0, 6, 8, 2]]),
    ('▃', &[[0, 5, 8, 3]]),
    ('▄', &[[0, 4, 8, 4]]),
    ('▅', &[[0, 3, 8, 5]]),
    ('▆', &[[0, 2, 8, 6]]),
    ('▇', &[[0, 1, 8, 7]]),
    ('█', &[[0, 0, 8, 8]]),
    ('▉', &[[0, 0, 7, 8]]),
    ('▊', &[[0, 0, 6, 8]]),
    ('▋', &[[0, 0, 5, 8]]),
    ('▌', &[[0, 0, 4, 8]]),
    ('▍', &[[0, 0, 3, 8]]),
    ('▎', &[[0, 0, 2, 8]]),
    ('▏', &[[0, 0, 1, 8]]),
    ('▐', &[[4, 0, 4, 8]]),
    ('▔', &[[0, 0, 8, 1]]),
    ('▕', &[[7, 0, 1, 8]]),
    ('▖', &[[0, 4, 4, 4]]),
    ('▗', &[[4, 4, 4, 4]]),
    ('▘', &[[0, 0, 4, 4]]),
    ('▙', &[[0, 0, 4, 8], [0, 4, 8, 4]]),
    ('▚', &[[0, 0, 4, 4], [4, 4, 4, 4]]),
    ('▛', &[[0, 0, 4, 8], [4, 0, 4, 4]]),
    ('▜', &[[0, 0, 8, 4], [4, 0, 4, 8]]),
    ('▝', &[[4, 0, 4, 4]]),
    ('▞', &[[4, 0, 4, 4], [0, 4, 4, 4]]),
    ('▟', &[[4, 0, 4, 8], [0, 4, 8, 4]]),
    ('\u{1fb70}', &[[1, 0, 1, 8]]),
    ('\u{1fb71}', &[[2, 0, 1, 8]]),
    ('\u{1fb72}', &[[3, 0, 1, 8]]),
    ('\u{1fb73}', &[[4, 0, 1, 8]]),
    ('\u{1fb74}', &[[5, 0, 1, 8]]),
    ('\u{1fb75}', &[[6, 0, 1, 8]]),
    ('\u{1fb76}', &[[0, 1, 8, 1]]),
    ('\u{1fb77}', &[[0, 2, 8, 1]]),
    ('\u{1fb78}', &[[0, 3, 8, 1]]),
    ('\u{1fb79}', &[[0, 4, 8, 1]]),
    ('\u{1fb7a}', &[[0, 5, 8, 1]]),
    ('\u{1fb7b}', &[[0, 6, 8, 1]]),
    ('\u{1fb7c}', &[[0, 0, 1, 8], [0, 7, 8, 1]]),
    ('\u{1fb7d}', &[[0, 0, 1, 8], [0, 0, 8, 1]]),
    ('\u{1fb7e}', &[[7, 0, 1, 8], [0, 0, 8, 1]]),
    ('\u{1fb7f}', &[[7, 0, 1, 8], [0, 7, 8, 1]]),
    ('\u{1fb80}', &[[0, 0, 8, 1], [0, 7, 8, 1]]),
    (
        '\u{1fb81}',
        &[[0, 0, 8, 1], [0, 2, 8, 1], [0, 4, 8, 1], [0, 7, 8, 1]],
    ),
    ('\u{1fb82}', &[[0, 0, 8, 2]]),
    ('\u{1fb83}', &[[0, 0, 8, 3]]),
    ('\u{1fb84}', &[[0, 0, 8, 5]]),
    ('\u{1fb85}', &[[0, 0, 8, 6]]),
    ('\u{1fb86}', &[[0, 0, 8, 7]]),
    ('\u{1fb87}', &[[6, 0, 2, 8]]),
    ('\u{1fb88}', &[[5, 0, 3, 8]]),
    ('\u{1fb89}', &[[3, 0, 5, 8]]),
    ('\u{1fb8a}', &[[2, 0, 6, 8]]),
    ('\u{1fb8b}', &[[1, 0, 7, 8]]),
    (
        '\u{1fb95}',
        &[
            [0, 0, 2, 2],
            [4, 0, 2, 2],
            [2, 2, 2, 2],
            [6, 2, 2, 2],
            [0, 4, 2, 2],
            [4, 4, 2, 2],
            [2, 6, 2, 2],
            [6, 6, 2, 2],
        ],
    ),
    (
        '\u{1fb96}',
        &[
            [2, 0, 2, 2],
            [6, 0, 2, 2],
            [0, 2, 2, 2],
            [4, 2, 2, 2],
            [2, 4, 2, 2],
            [6, 4, 2, 2],
            [0, 6, 2, 2],
            [4, 6, 2, 2],
        ],
    ),
    ('\u{1fb97}', &[[0, 2, 8, 2], [0, 6, 8, 2]]),
];

const SHADES: [(char, &[&[u8]]); 3] = [
    (
        '░',
        &[&[1, 0, 0, 0], &[0, 0, 0, 0], &[0, 0, 1, 0], &[0, 0, 0, 0]],
    ),
    ('▒', &[&[1, 0], &[0, 0], &[0, 1], &[0, 0]]),
    ('▓', &[&[0, 1], &[1, 1], &[1, 0], &[1, 1]]),
];

struct Vector {
    glyph: char,
    path: &'static str,
    is_stroke: bool,
    padding: [f32; 2],
}

const VECTORS: [Vector; 19] = [
    Vector {
        glyph: '\u{e0a0}',
        path: "M.3,1 L.03,1 L.03,.88 C.03,.82,.06,.78,.11,.73 C.15,.7,.2,.68,.28,.65 L.43,.6 C.49,.58,.53,.56,.56,.53 C.59,.5,.6,.47,.6,.43 L.6,.27 L.4,.27 L.69,.1 L.98,.27 L.78,.27 L.78,.46 C.78,.52,.76,.56,.72,.61 C.68,.66,.63,.67,.56,.7 L.48,.72 C.42,.74,.38,.76,.35,.78 C.32,.8,.31,.84,.31,.88 L.31,1 M.3,.5 L.03,.59 L.03,.09 L.3,.09 L.3,.655",
        is_stroke: false,
        padding: [0.0, 0.0],
    },
    Vector {
        glyph: '\u{e0a1}',
        path: "M.7,.4 L.7,.47 L.2,.47 L.2,.03 L.355,.03 L.355,.4 L.705,.4 M.7,.5 L.86,.5 L.86,.95 L.69,.95 L.44,.66 L.46,.86 L.46,.95 L.3,.95 L.3,.49 L.46,.49 L.71,.78 L.69,.565 L.69,.5",
        is_stroke: false,
        padding: [0.0, 0.0],
    },
    Vector {
        glyph: '\u{e0a2}',
        path: "M.25,.94 C.16,.94,.11,.92,.11,.87 L.11,.53 C.11,.48,.15,.455,.23,.45 L.23,.3 C.23,.25,.26,.22,.31,.19 C.36,.16,.43,.15,.51,.15 C.59,.15,.66,.16,.71,.19 C.77,.22,.79,.26,.79,.3 L.79,.45 C.87,.45,.91,.48,.91,.53 L.91,.87 C.91,.92,.86,.94,.77,.94 L.24,.94 M.53,.2 C.49,.2,.45,.21,.42,.23 C.39,.25,.38,.27,.38,.3 L.38,.45 L.68,.45 L.68,.3 C.68,.27,.67,.25,.64,.23 C.61,.21,.58,.2,.53,.2 M.58,.82 L.58,.66 C.63,.65,.65,.63,.65,.6 C.65,.58,.64,.57,.61,.56 C.58,.55,.56,.54,.52,.54 C.48,.54,.46,.55,.43,.56 C.4,.57,.39,.59,.39,.6 C.39,.63,.41,.64,.46,.66 L.46,.82 L.57,.82",
        is_stroke: false,
        padding: [0.0, 0.0],
    },
    Vector {
        glyph: '\u{e0b0}',
        path: "M0,0 L1,.5 L0,1",
        is_stroke: false,
        padding: [0.0, 2.0],
    },
    Vector {
        glyph: '\u{e0b1}',
        path: "M-1,-.5 L1,.5 L-1,1.5",
        is_stroke: true,
        padding: [1.0, 1.0],
    },
    Vector {
        glyph: '\u{e0b2}',
        path: "M1,0 L0,.5 L1,1",
        is_stroke: false,
        padding: [2.0, 0.0],
    },
    Vector {
        glyph: '\u{e0b3}',
        path: "M2,-.5 L0,.5 L2,1.5",
        is_stroke: true,
        padding: [1.0, 1.0],
    },
    Vector {
        glyph: '\u{e0b4}',
        path: "M0,0 L0,1 C0.552,1,1,0.776,1,.5 C1,0.224,0.552,0,0,0",
        is_stroke: false,
        padding: [0.0, 1.0],
    },
    Vector {
        glyph: '\u{e0b5}',
        path: "M.2,1 C.422,1,.8,.826,.78,.5 C.8,.174,0.422,0,.2,0",
        is_stroke: true,
        padding: [0.0, 1.0],
    },
    Vector {
        glyph: '\u{e0b6}',
        path: "M1,0 L1,1 C0.448,1,0,0.776,0,.5 C0,0.224,0.448,0,1,0",
        is_stroke: false,
        padding: [1.0, 0.0],
    },
    Vector {
        glyph: '\u{e0b7}',
        path: "M.8,1 C0.578,1,0.2,.826,.22,.5 C0.2,0.174,0.578,0,0.8,0",
        is_stroke: true,
        padding: [1.0, 0.0],
    },
    Vector {
        glyph: '\u{e0b8}',
        path: "M-.5,-.5 L1.5,1.5 L-.5,1.5",
        is_stroke: false,
        padding: [0.0, 0.0],
    },
    Vector {
        glyph: '\u{e0b9}',
        path: "M-.5,-.5 L1.5,1.5",
        is_stroke: true,
        padding: [1.0, 1.0],
    },
    Vector {
        glyph: '\u{e0ba}',
        path: "M1.5,-.5 L-.5,1.5 L1.5,1.5",
        is_stroke: false,
        padding: [0.0, 0.0],
    },
    Vector {
        glyph: '\u{e0bb}',
        path: "M1.5,-.5 L-.5,1.5",
        is_stroke: true,
        padding: [1.0, 1.0],
    },
    Vector {
        glyph: '\u{e0bc}',
        path: "M1.5,-.5 L-.5,1.5 L-.5,-.5",
        is_stroke: false,
        padding: [0.0, 0.0],
    },
    Vector {
        glyph: '\u{e0bd}',
        path: "M1.5,-.5 L-.5,1.5",
        is_stroke: true,
        padding: [1.0, 1.0],
    },
    Vector {
        glyph: '\u{e0be}',
        path: "M-.5,-.5 L1.5,1.5 L1.5,-.5",
        is_stroke: false,
        padding: [0.0, 0.0],
    },
    Vector {
        glyph: '\u{e0bf}',
        path: "M-.5,-.5 L1.5,1.5",
        is_stroke: true,
        padding: [1.0, 1.0],
    },
];

#[derive(Clone, Copy, Debug, PartialEq)]
struct Metrics {
    width: u32,
    height: u32,
    line: f32,
    vector_line: f32,
}

impl Metrics {
    fn new(size: Vec2, pixels_per_point: f32, font_size: f32) -> Self {
        let device = |length: f32| (length * pixels_per_point).round().max(1.0) as u32;
        Self {
            width: device(size.x),
            height: device(size.y),
            line: pixels_per_point.round().max(1.0),
            vector_line: font_size * pixels_per_point / VECTOR_LINE_DIVISOR,
        }
    }

    fn size(self) -> Vec2 {
        Vec2::new(self.width as f32, self.height as f32)
    }

    fn snap(self, position: f32) -> f32 {
        (position - self.line * HALF + HALF).floor() + self.line * HALF
    }

    fn center(self) -> Vec2 {
        let center = self.size() * HALF;
        Vec2::new(self.snap(center.x), self.snap(center.y))
    }

    fn thickness(self, weight: u16) -> f32 {
        match weight {
            0 => 0.0,
            HEAVY => self.line * HEAVY_LINES,
            _ => self.line,
        }
    }

    fn stroke(width: f32) -> Stroke {
        Stroke {
            width,
            miter_limit: MITER_LIMIT,
            ..Default::default()
        }
    }
}

#[derive(Debug, PartialEq)]
struct Mask {
    width: u32,
    height: u32,
    margin: u32,
    alpha: Vec<u8>,
}

impl Mask {
    fn filled(metrics: Metrics, margin: u32, path: Option<Path>) -> Option<Self> {
        let (width, height) = (metrics.width + margin * 2, metrics.height + margin * 2);
        let mut pixmap = Pixmap::new(width, height)?;
        let mut paint = Paint::default();
        paint.set_color(tiny_skia::Color::WHITE);
        paint.anti_alias = true;
        pixmap.fill_path(
            &path?,
            &paint,
            FillRule::Winding,
            Transform::from_translate(margin as f32, margin as f32),
            None,
        );
        Some(Self {
            width,
            height,
            margin,
            alpha: pixmap.pixels().iter().map(|pixel| pixel.alpha()).collect(),
        })
    }

    fn image(&self) -> ColorImage {
        ColorImage::new(
            [self.width as usize, self.height as usize],
            self.alpha
                .iter()
                .map(|alpha| Color32::from_white_alpha(*alpha))
                .collect(),
        )
    }
}

fn find<Value: Copy>(table: &[(char, Value)], glyph: char) -> Option<Value> {
    table
        .iter()
        .find(|(candidate, _)| *candidate == glyph)
        .map(|(_, value)| *value)
}

fn push_area(builder: &mut PathBuilder, [left, top, right, bottom]: [f32; 4]) {
    if right > left
        && bottom > top
        && let Some(area) = tiny_skia::Rect::from_ltrb(left, top, right, bottom)
    {
        builder.push_rect(area);
    }
}

fn arms(metrics: Metrics, arms: u16) -> Option<Path> {
    let [up, right, down, left] =
        [12, 8, 4, 0].map(|shift| metrics.thickness((arms >> shift) & 0xf));
    let (center, size) = (metrics.center(), metrics.size());
    let reach = |first: f32, second: f32| first.max(second).max(metrics.line) * HALF;
    let (across, along) = (reach(left, right), reach(up, down));
    let mut builder = PathBuilder::new();
    for (width, top, bottom) in [
        (up, 0.0, center.y + across),
        (down, center.y - across, size.y),
    ] {
        push_area(
            &mut builder,
            [
                center.x - width * HALF,
                top,
                center.x + width * HALF,
                bottom,
            ],
        );
    }
    for (width, start, end) in [
        (left, 0.0, center.x + along),
        (right, center.x - along, size.x),
    ] {
        push_area(
            &mut builder,
            [start, center.y - width * HALF, end, center.y + width * HALF],
        );
    }
    builder.finish()
}

fn doubles(metrics: Metrics, lines: &str) -> Option<Path> {
    let (center, size) = (metrics.size() * HALF, metrics.size());
    let gap = size.x * DOUBLE_GAP;
    let steps = |center: f32, end: f32| {
        [
            0.0,
            metrics.snap(center - gap),
            metrics.snap(center),
            metrics.snap(center + gap),
            end,
        ]
    };
    let (columns, rows) = (steps(center.x, size.x), steps(center.y, size.y));
    let mut builder = PathBuilder::new();
    for line in lines.split(' ') {
        for (index, point) in line.as_bytes().as_chunks::<2>().0.iter().enumerate() {
            let [x, y] = point.map(|step| usize::from(step - b'0'));
            if index == 0 {
                builder.move_to(columns[x], rows[y]);
            } else {
                builder.line_to(columns[x], rows[y]);
            }
        }
    }
    builder
        .finish()?
        .stroke(&Metrics::stroke(metrics.line), 1.0)
}

fn dashed(metrics: Metrics, dashes: &Dashes) -> Option<Path> {
    let line = metrics.thickness(if dashes.is_heavy { HEAVY } else { LIGHT }) * HALF;
    let (center, size) = (metrics.center(), metrics.size());
    let mut builder = PathBuilder::new();
    for [start, end] in dashes.spans {
        let length = if dashes.is_vertical { size.y } else { size.x };
        let start = (start * length).round();
        let end = (end * length).round().max(start + 1.0);
        push_area(
            &mut builder,
            if dashes.is_vertical {
                [center.x - line, start, center.x + line, end]
            } else {
                [start, center.y - line, end, center.y + line]
            },
        );
    }
    builder.finish()
}

fn curve(metrics: Metrics, is_right: bool, is_bottom: bool) -> Option<Path> {
    let (center, size) = (metrics.center(), metrics.size());
    let edge = if is_right { size.x } else { 0.0 };
    let (end, turn) = if is_bottom {
        (size.y, (size.y + size.x) * HALF)
    } else {
        (0.0, (size.y - size.x) * HALF)
    };
    let turn = metrics.snap(turn);
    let mut builder = PathBuilder::new();
    builder.move_to(center.x, end);
    builder.line_to(center.x, turn);
    builder.cubic_to(center.x, turn, center.x, center.y, edge, center.y);
    builder
        .finish()?
        .stroke(&Metrics::stroke(metrics.line), 1.0)
}

fn diagonals(metrics: Metrics, is_rising: bool, is_falling: bool) -> Option<Path> {
    let size = metrics.size();
    let mut builder = PathBuilder::new();
    if is_rising {
        builder.move_to(size.x, 0.0);
        builder.line_to(0.0, size.y);
    }
    if is_falling {
        builder.move_to(0.0, 0.0);
        builder.line_to(size.x, size.y);
    }
    builder
        .finish()?
        .stroke(&Metrics::stroke(metrics.line), 1.0)
}

fn blocks(metrics: Metrics, blocks: &[[u8; 4]]) -> Option<Path> {
    let edges = |start: u8, length: u8, size: f32| {
        let edge = |eighths: u8| (f32::from(eighths) * size / EIGHTHS).round();
        let first = edge(start).min(size - 1.0);
        (first, edge(start + length).max(first + 1.0))
    };
    let mut builder = PathBuilder::new();
    for [x, y, width, height] in blocks {
        let (left, right) = edges(*x, *width, metrics.width as f32);
        let (top, bottom) = edges(*y, *height, metrics.height as f32);
        push_area(&mut builder, [left, top, right, bottom]);
    }
    builder.finish()
}

fn vector(metrics: Metrics, vector: &Vector) -> Option<Path> {
    let size = metrics.size();
    let [left, right] = vector
        .padding
        .map(|padding| padding * metrics.vector_line * HALF);
    let mut builder = PathBuilder::new();
    for instruction in vector.path.split(' ') {
        let (command, points) = instruction.split_at(1);
        let points = points
            .split(',')
            .map(str::parse::<f32>)
            .collect::<Result<Vec<_>, _>>()
            .ok()?
            .as_chunks::<2>()
            .0
            .iter()
            .map(|[x, y]| (left + x * (size.x - left - right), y * size.y))
            .collect::<Vec<_>>();
        match (command, points.as_slice()) {
            ("M", [(x, y)]) => builder.move_to(*x, *y),
            ("L", [(x, y)]) => builder.line_to(*x, *y),
            ("C", [first, second, end]) => {
                builder.cubic_to(first.0, first.1, second.0, second.1, end.0, end.1);
            }
            _ => return None,
        }
    }
    let path = builder.finish()?;
    if vector.is_stroke {
        return path.stroke(&Metrics::stroke(metrics.vector_line), 1.0);
    }
    Some(path)
}

fn shade(metrics: Metrics, pattern: &[&[u8]]) -> Mask {
    Mask {
        width: metrics.width,
        height: metrics.height,
        margin: 0,
        alpha: (0..metrics.height as usize)
            .flat_map(|y| (0..metrics.width as usize).map(move |x| (x, y)))
            .map(|(x, y)| {
                let row = pattern[y % pattern.len()];
                row[x % row.len()] * u8::MAX
            })
            .collect(),
    }
}

fn mask(metrics: Metrics, glyph: char) -> Option<Mask> {
    if let Some(pattern) = find(&SHADES, glyph) {
        return Some(shade(metrics, pattern));
    }
    if let Some((_, is_rising, is_falling)) = DIAGONALS
        .iter()
        .find(|(candidate, _, _)| *candidate == glyph)
    {
        let margin = metrics.line.ceil() as u32;
        return Mask::filled(metrics, margin, diagonals(metrics, *is_rising, *is_falling));
    }
    let path = if let Some(weights) = find(&ARMS, glyph) {
        arms(metrics, weights)
    } else if let Some(boxes) = find(&BLOCKS, glyph) {
        blocks(metrics, boxes)
    } else if let Some(lines) = find(&DOUBLES, glyph) {
        doubles(metrics, lines)
    } else if let Some(dashes) = DASHED.iter().find(|dashes| dashes.glyph == glyph) {
        dashed(metrics, dashes)
    } else if let Some((_, is_right, is_bottom)) =
        CURVES.iter().find(|(candidate, _, _)| *candidate == glyph)
    {
        curve(metrics, *is_right, *is_bottom)
    } else {
        vector(
            metrics,
            VECTORS.iter().find(|vector| vector.glyph == glyph)?,
        )
    };
    Mask::filled(metrics, 0, path)
}

struct Sprite {
    texture: TextureHandle,
    margin: f32,
}

#[derive(Default)]
struct Atlas {
    sheets: Vec<(Metrics, HashMap<char, Option<Sprite>>)>,
}

impl Atlas {
    fn select(&mut self, metrics: Metrics) {
        let sheet = self
            .sheets
            .iter()
            .position(|(sheet, _)| *sheet == metrics)
            .map(|index| self.sheets.remove(index))
            .unwrap_or_else(|| (metrics, HashMap::new()));
        self.sheets.push(sheet);
        let retired = self.sheets.len().saturating_sub(RETAINED_SHEETS);
        self.sheets.drain(..retired);
    }

    fn sprite(
        &mut self,
        context: &egui::Context,
        metrics: Metrics,
        glyph: char,
    ) -> Option<&Sprite> {
        let (_, sprites) = self
            .sheets
            .iter_mut()
            .rev()
            .find(|(sheet, _)| *sheet == metrics)?;
        sprites
            .entry(glyph)
            .or_insert_with(|| {
                let mask = mask(metrics, glyph)?;
                Some(Sprite {
                    texture: context.load_texture(
                        format!("{SHEETS}-{:x}", u32::from(glyph)),
                        mask.image(),
                        TextureOptions::NEAREST,
                    ),
                    margin: mask.margin as f32,
                })
            })
            .as_ref()
    }
}

/// The box drawing, block and powerline characters of one painted grid. xterm draws them as shapes
/// that fill the cell instead of font glyphs, so lines and fills continue into the next cell
/// whatever the font is. Each character is drawn into a texture once per cell size and every cell
/// adds one quad, so a screen full of borders costs less than the same screen of text.
pub(crate) struct Glyphs {
    context: egui::Context,
    metrics: Metrics,
    pixels_per_point: f32,
    atlas: Arc<Mutex<Atlas>>,
    meshes: BTreeMap<char, Mesh>,
}

impl Glyphs {
    pub(crate) fn new(
        context: &egui::Context,
        cell: Vec2,
        pixels_per_point: f32,
        font_size: f32,
    ) -> Self {
        let metrics = Metrics::new(cell, pixels_per_point, font_size);
        let atlas = context.data_mut(|data| {
            data.get_temp_mut_or_default::<Arc<Mutex<Atlas>>>(egui::Id::new(SHEETS))
                .clone()
        });
        atlas
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .select(metrics);
        Self {
            context: context.clone(),
            metrics,
            pixels_per_point,
            atlas,
            meshes: BTreeMap::new(),
        }
    }

    /// Adds `glyph` to the cell whose top left is `origin`, or returns `false` when the font draws
    /// it.
    pub(crate) fn push(&mut self, glyph: char, origin: Pos2, color: Color32) -> bool {
        if !matches!(
            glyph,
            '\u{2500}'..='\u{259f}' | '\u{e0a0}'..='\u{e0bf}' | '\u{1fb70}'..='\u{1fb97}'
        ) {
            return false;
        }
        let mut atlas = self.atlas.lock().unwrap_or_else(PoisonError::into_inner);
        let Some(sprite) = atlas.sprite(&self.context, self.metrics, glyph) else {
            return false;
        };
        let margin = Vec2::splat(sprite.margin);
        let area = Rect::from_min_size(
            origin - margin / self.pixels_per_point,
            (self.metrics.size() + margin * 2.0) / self.pixels_per_point,
        );
        self.meshes
            .entry(glyph)
            .or_insert_with(|| Mesh::with_texture(sprite.texture.id()))
            .add_rect_with_uv(area, FULL_UV, color);
        true
    }

    /// The glyphs pushed since the last call.
    pub(crate) fn take(&mut self) -> Shape {
        Shape::Vec(
            std::mem::take(&mut self.meshes)
                .into_values()
                .map(Shape::mesh)
                .collect(),
        )
    }
}

#[cfg(test)]
#[path = "terminal-glyphs-tests.rs"]
mod tests;
