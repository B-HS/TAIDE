use egui::{Pos2, RawInput};

use super::*;
use crate::ui_tokens::DISABLED_OPACITY;

const ROWS: usize = 3;
const ROW: Rect = Rect {
    min: Pos2::new(10.0, 10.0),
    max: Pos2::new(110.0, 42.0),
};
const INPUT_ROW: Rect = Rect {
    min: Pos2::new(10.0, 10.0),
    max: Pos2::new(250.0, 46.0),
};
const LIST: Rect = Rect {
    min: Pos2::new(20.0, 30.0),
    max: Pos2::new(260.0, 400.0),
};
const SEPARATOR: Color32 = Color32::from_rgb(1, 2, 3);
const FOREGROUND: Color32 = Color32::from_rgb(200, 210, 220);
const MUTED: Color32 = Color32::from_rgb(90, 91, 92);
const PLACEHOLDER: &str = "Search fonts...";
const EMPTY_TEXT: &str = "No results";
const HEADING: &str = "Files";
const SHORTCUT: &str = "⌘K ⌘S";
const ICON_TOLERANCE: f32 = 0.5;

fn frame(paint: impl FnOnce(&mut Ui)) -> egui::FullOutput {
    let context = egui::Context::default();
    let mut paint = Some(paint);
    let mut output = context.run_ui(RawInput::default(), |ui| {
        if let Some(paint) = paint.take() {
            paint(ui);
        }
    });
    output.textures_delta.clear();
    output
}

fn texts(output: &egui::FullOutput) -> Vec<(Pos2, Arc<Galley>)> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => Some((text.pos, text.galley.clone())),
            _ => None,
        })
        .collect()
}

fn text<'a>(texts: &'a [(Pos2, Arc<Galley>)], value: &str) -> &'a (Pos2, Arc<Galley>) {
    texts
        .iter()
        .find(|(_, galley)| galley.text() == value)
        .unwrap_or_else(|| panic!("{value} is painted"))
}

#[test]
fn 이동은_끝에서_순환하지_않고_처음과_끝으로_뛴다() {
    assert_eq!(target(None, ROWS, Navigation::Next), Some(0));
    assert_eq!(target(Some(0), ROWS, Navigation::Next), Some(1));
    assert_eq!(target(Some(ROWS - 1), ROWS, Navigation::Next), None);
    assert_eq!(target(Some(0), ROWS, Navigation::Previous), None);
    assert_eq!(target(None, ROWS, Navigation::Previous), None);
    assert_eq!(target(Some(1), ROWS, Navigation::First), Some(0));
    assert_eq!(target(Some(0), ROWS, Navigation::Last), Some(ROWS - 1));
    assert_eq!(target(Some(0), 0, Navigation::Next), None);
    assert_eq!(target(Some(0), ROWS, Navigation::Activate), None);
}

#[test]
fn 키는_화살표_cmd_끝_vim_결합_home_end_enter_escape로_바뀐다() {
    let ctrl = Modifiers::CTRL;
    let cmd = Modifiers {
        mac_cmd: true,
        command: true,
        ..Modifiers::NONE
    };
    assert_eq!(
        navigation(Key::ArrowDown, Modifiers::NONE),
        Some(Navigation::Next)
    );
    assert_eq!(
        navigation(Key::ArrowUp, Modifiers::NONE),
        Some(Navigation::Previous)
    );
    assert_eq!(navigation(Key::ArrowDown, cmd), Some(Navigation::Last));
    assert_eq!(navigation(Key::ArrowUp, cmd), Some(Navigation::First));
    for key in [Key::N, Key::J] {
        assert_eq!(navigation(key, ctrl), Some(Navigation::Next));
    }
    for key in [Key::P, Key::K] {
        assert_eq!(navigation(key, ctrl), Some(Navigation::Previous));
    }
    assert_eq!(navigation(Key::N, Modifiers::NONE), None);
    assert_eq!(navigation(Key::N, ctrl | Modifiers::SHIFT), None);
    assert_eq!(
        navigation(Key::Home, Modifiers::NONE),
        Some(Navigation::First)
    );
    assert_eq!(
        navigation(Key::End, Modifiers::NONE),
        Some(Navigation::Last)
    );
    assert_eq!(
        navigation(Key::Enter, Modifiers::NONE),
        Some(Navigation::Activate)
    );
    assert_eq!(
        navigation(Key::Escape, Modifiers::NONE),
        Some(Navigation::Dismiss)
    );
}

fn pressed(key: Key, modifiers: Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers,
    }
}

#[test]
fn 목록_키만_입력에서_꺼내고_받지_않은_키와_글자는_남긴다() {
    let context = egui::Context::default();
    let events = vec![
        pressed(Key::ArrowDown, Modifiers::NONE),
        pressed(Key::A, Modifiers::NONE),
        pressed(Key::Enter, Modifiers::NONE),
        pressed(Key::J, Modifiers::CTRL),
        egui::Event::Text("j".into()),
    ];
    let mut taken = Vec::new();
    let mut remaining = Vec::new();
    let mut output = context.run_ui(
        RawInput {
            events,
            ..Default::default()
        },
        |ui| {
            taken = take(ui.ctx(), |step| {
                !matches!(step, Navigation::Activate | Navigation::Dismiss)
            });
            remaining = ui.input(|input| input.events.clone());
        },
    );
    output.textures_delta.clear();
    assert_eq!(taken, vec![Navigation::Next, Navigation::Next]);
    assert_eq!(
        remaining,
        vec![
            pressed(Key::A, Modifiers::NONE),
            pressed(Key::Enter, Modifiers::NONE),
            egui::Event::Text("j".into()),
        ]
    );
}

#[test]
fn 선택_행은_list_active_배경과_1px_안쪽_accent_링_두_단서를_4px_반경으로_그린다() {
    let tokens = Tokens {
        list_active_background: Color32::from_rgb(40, 50, 60),
        accent_ring: Color32::from_rgb(200, 100, 0),
        ..Tokens::from_visuals(&egui::Visuals::dark())
    };
    let context = egui::Context::default();
    for (opacity, background, ring) in [
        (1.0, tokens.list_active_background, tokens.accent_ring),
        (
            DISABLED_OPACITY,
            tokens
                .list_active_background
                .gamma_multiply(DISABLED_OPACITY),
            tokens.accent_ring.gamma_multiply(DISABLED_OPACITY),
        ),
    ] {
        let mut output = context.run_ui(RawInput::default(), |ui| {
            paint_selected(ui.painter(), ROW, opacity, &tokens)
        });
        output.textures_delta.clear();
        let shape = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect) if rect.rect == ROW => Some(rect.clone()),
                _ => None,
            })
            .unwrap();
        assert_eq!(shape.fill, background);
        assert_eq!(shape.stroke, Stroke::new(BORDER_WIDTH, ring));
        assert_eq!(shape.stroke_kind, StrokeKind::Inside);
        assert_eq!(
            shape.corner_radius,
            egui::CornerRadius::same(RADIUS_SM as u8)
        );
    }
}

#[test]
fn 입력_줄은_아래_1px_테두리와_50퍼센트_16px_lucide_검색_아이콘을_12px_안쪽에_두고_8px_뒤에_글자칸을_둔다()
 {
    let mut layout = None;
    let mut texture = None;
    let output = frame(|ui| {
        layout = Some(paint_input(ui.painter(), INPUT_ROW, SEPARATOR, FOREGROUND));
        texture = lucide_icons::texture(ui.ctx(), Lucide::Search, INPUT_ICON_SIZE);
    });
    let layout = layout.unwrap();
    assert_eq!(INPUT_HEIGHT, INPUT_ROW.height());
    assert_eq!(layout.icon.size(), Vec2::splat(INPUT_ICON_SIZE));
    assert_eq!(layout.icon.left(), INPUT_ROW.left() + INPUT_PADDING_X);
    assert_eq!(layout.field.left(), layout.icon.right() + INPUT_GAP);
    assert_eq!(layout.field.right(), INPUT_ROW.right() - INPUT_PADDING_X);
    assert_eq!(layout.field.top(), INPUT_ROW.top());
    assert_eq!(layout.field.bottom(), INPUT_ROW.bottom() - BORDER_WIDTH);
    assert_eq!(layout.icon.center().y, layout.field.center().y);
    assert!(output.shapes.iter().any(|clipped| matches!(
        &clipped.shape,
        egui::Shape::LineSegment { points, stroke }
            if points[0].y == INPUT_ROW.bottom() - BORDER_WIDTH / 2.0
                && points[0].x == INPUT_ROW.left()
                && points[1].x == INPUT_ROW.right()
                && *stroke == Stroke::new(BORDER_WIDTH, SEPARATOR)
    )));
    let icon = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Mesh(mesh) if Some(mesh.texture_id) == texture => Some(mesh.clone()),
            _ => None,
        })
        .expect("the lucide search icon is painted");
    let bounds = icon.calc_bounds();
    assert!((bounds.center() - layout.icon.center()).length() <= ICON_TOLERANCE);
    assert!((bounds.width() - INPUT_ICON_SIZE).abs() <= ICON_TOLERANCE * 2.0);
    assert!(
        icon.vertices
            .iter()
            .all(|vertex| vertex.color == FOREGROUND.gamma_multiply(INPUT_ICON_OPACITY))
    );
}

#[test]
fn 입력_글자칸은_테두리_없이_글자칸을_채우고_placeholder를_muted_색과_주어진_크기로_그린다() {
    let field_rect = Rect::from_min_max(Pos2::new(46.0, 10.0), Pos2::new(238.0, 45.0));
    let mut response = None;
    let output = frame(|ui| {
        let mut search = String::new();
        response = Some(show_field(
            ui,
            field_rect,
            field(
                &mut search,
                Id::new("command-list-field"),
                TextSize::Xs,
                FOREGROUND,
                PLACEHOLDER,
            ),
            MUTED,
        ));
    });
    assert_eq!(response.unwrap().rect, field_rect);
    let texts = texts(&output);
    let (position, placeholder) = text(&texts, PLACEHOLDER);
    let format = &placeholder.job.sections[0].format;
    assert_eq!(format.color, MUTED);
    assert_eq!(format.font_id.size, TextSize::Xs.font_size());
    assert_eq!(position.x, field_rect.left());
    assert!(
        (position.y + placeholder.size().y / 2.0 - field_rect.center().y).abs() <= ICON_TOLERANCE
    );
    assert!(!output.shapes.iter().any(|clipped| matches!(
        &clipped.shape,
        egui::Shape::Rect(rect) if rect.rect.intersects(field_rect)
            && (rect.fill.a() > 0 || (rect.stroke.width > 0.0 && rect.stroke.color.a() > 0))
    )));
}

#[test]
fn 빈_상태는_기본이_위아래_24px_14px이고_좁은_변형이_16px_12px이며_가운데에_그린다() {
    for (style, size, padding_y) in [
        (Empty::Default, TextSize::Sm, EMPTY_PADDING_Y),
        (Empty::Compact, TextSize::Xs, COMPACT_EMPTY_PADDING_Y),
    ] {
        let mut rect = None;
        let output = frame(|ui| {
            ui.scope_builder(egui::UiBuilder::new().max_rect(LIST), |ui| {
                rect = Some(empty(ui, EMPTY_TEXT, style, MUTED));
            });
        });
        let rect = rect.unwrap();
        assert_eq!(rect.width(), LIST.width());
        assert_eq!(rect.top(), LIST.top());
        assert_eq!(rect.height(), size.line_height() + padding_y * 2.0);
        let texts = texts(&output);
        let (position, galley) = text(&texts, EMPTY_TEXT);
        assert_eq!(
            *position,
            Pos2::new(rect.center().x, rect.top() + padding_y)
        );
        assert_eq!(galley.job.halign, egui::Align::Center);
        let format = &galley.job.sections[0].format;
        assert_eq!(format.font_id.size, size.font_size());
        assert_eq!(format.color, MUTED);
    }
}

#[test]
fn 그룹_머리는_좌우_8px_위아래_6px에_12px_medium으로_그리고_제목_오른쪽_남은_칸을_돌려준다() {
    let rect = Rect::from_min_size(LIST.min, Vec2::new(LIST.width(), HEADING_HEIGHT));
    let mut trailing = None;
    let mut family = None;
    let output = frame(|ui| {
        trailing = Some(paint_heading(ui, rect, HEADING, MUTED));
        family = Some(crate::font_families::medium(ui));
    });
    assert_eq!(
        HEADING_HEIGHT,
        TextSize::Xs.line_height() + HEADING_PADDING_Y * 2.0
    );
    let texts = texts(&output);
    let (position, title) = text(&texts, HEADING);
    assert_eq!(
        *position,
        Pos2::new(
            rect.left() + HEADING_PADDING_X,
            rect.top() + HEADING_PADDING_Y
        )
    );
    let format = &title.job.sections[0].format;
    assert_eq!(format.font_id.size, TextSize::Xs.font_size());
    assert_eq!(Some(&format.font_id.family), family.as_ref());
    assert_eq!(format.color, MUTED);
    let trailing = trailing.unwrap();
    assert_eq!(trailing.left(), position.x + title.size().x);
    assert_eq!(trailing.right(), rect.right() - HEADING_PADDING_X);
    assert_eq!(trailing.top(), rect.top() + HEADING_PADDING_Y);
    assert_eq!(trailing.bottom(), rect.bottom() - HEADING_PADDING_Y);
}

#[test]
fn 단축키는_12px_tracking_widest로_내용칸_오른쪽_끝_세로_가운데에_그린다() {
    let content = Rect::from_min_max(Pos2::new(18.0, 36.0), Pos2::new(252.0, 56.0));
    let mut painted = None;
    let output = frame(|ui| {
        let galley = shortcut(ui, SHORTCUT, content.width(), MUTED);
        painted = Some(paint_shortcut(ui.painter(), content, galley, MUTED));
    });
    let painted = painted.unwrap();
    let texts = texts(&output);
    let (position, galley) = text(&texts, SHORTCUT);
    assert_eq!(*position, painted.min);
    assert_eq!(painted.right(), content.right());
    assert_eq!(painted.center().y, content.center().y);
    let format = &galley.job.sections[0].format;
    assert_eq!(format.font_id.size, TextSize::Xs.font_size());
    assert_eq!(format.extra_letter_spacing, SHORTCUT_LETTER_SPACING);
    assert_eq!(format.color, MUTED);
}

#[test]
fn 머리글과_단축키와_빈_상태_글은_원본_줄_상자의_세로_가운데에_그린다() {
    let heading = Rect::from_min_size(LIST.min, Vec2::new(LIST.width(), HEADING_HEIGHT));
    let mut nothing = Rect::NOTHING;
    let output = frame(|ui| {
        paint_heading(ui, heading, HEADING, MUTED);
        let galley = shortcut(ui, SHORTCUT, ROW.width(), MUTED);
        paint_shortcut(ui.painter(), ROW, galley, MUTED);
        ui.scope_builder(egui::UiBuilder::new().max_rect(LIST), |ui| {
            nothing = empty(ui, EMPTY_TEXT, Empty::Default, MUTED);
        });
    });
    for (text, rect) in [(HEADING, heading), (SHORTCUT, ROW), (EMPTY_TEXT, nothing)] {
        let painted = crate::line_text::tests::painted(&output, text).center().y;
        assert!(
            (painted - rect.center().y).abs() <= crate::line_text::tests::HALF_PIXEL,
            "{text}: {painted} in {rect:?}"
        );
    }
}
