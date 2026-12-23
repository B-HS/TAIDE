use super::*;
use taide_model::{ids::ProjectId, paths::AppPaths};
use taide_runtime::{AppState, locale_actions, theme_actions};

const SCREEN: [f32; 2] = [500.0, 500.0];
const FRAME_TIME: f64 = 0.1;
const FINE_FRAME: f64 = 0.05;

#[test]
fn native_theme_color_picker는_hex_hsv와_shared_color_범위를_보존한다() {
    for (input, expected) in [
        ("#abc", "#aabbcc"),
        ("#F00", "#ff0000"),
        ("#ABC123", "#abc123"),
        ("#11223300", "#112233"),
        (" #00ff00 ", "#00ff00"),
        ("#000000", "#000000"),
        ("#ffffff", "#ffffff"),
    ] {
        assert_eq!(Hsv::from_color(input).unwrap().hex(), expected);
        crate::presentation::parse_color(input, "fixture").unwrap();
    }
    for value in ["transparent", " TRANSPARENT "] {
        assert!(Hsv::from_color(value).is_none());
        assert_eq!(
            crate::presentation::parse_color(value, "fixture").unwrap(),
            Color32::TRANSPARENT
        );
    }
    for value in [
        "#abcd",
        "#12345",
        "#1234567",
        "#123456789",
        "#ＡＢＣ",
        "$palette",
        "red",
        "#ggg",
        "",
    ] {
        assert!(Hsv::from_color(value).is_none());
        assert!(crate::presentation::parse_color(value, "fixture").is_err());
    }
    assert_eq!(
        crate::presentation::parse_color("#abc", "fixture").unwrap(),
        Color32::from_rgb(170, 187, 204)
    );
    assert_eq!(
        crate::presentation::parse_color("#11223380", "fixture").unwrap(),
        Color32::from_rgba_unmultiplied(17, 34, 51, 128)
    );
    for (hue, color) in [
        (0.0, "#ff0000"),
        (60.0, "#ffff00"),
        (120.0, "#00ff00"),
        (180.0, "#00ffff"),
        (240.0, "#0000ff"),
        (300.0, "#ff00ff"),
        (360.0, "#ff0000"),
    ] {
        assert_eq!(
            Hsv {
                h: hue,
                s: 1.0,
                v: 1.0
            }
            .hex(),
            color
        );
    }
}

struct Fixture {
    context: egui::Context,
    picker: Picker,
    locale: ResolvedLocale,
    appearance: Appearance,
    value: String,
    time: f64,
    frame_time: f64,
    outside_focus: Option<Id>,
    left: f32,
}

impl Fixture {
    fn new() -> Self {
        let state = AppState::new(AppPaths::new(
            std::env::temp_dir().join(format!("taide-native-color-picker-{}", ProjectId::new())),
        ));
        let theme = theme_actions::theme_get(&state, "taide-dark".into()).unwrap();
        let locale = locale_actions::locale_get_for_language(&state, "en", "en").unwrap();
        let mut picker = Picker::new("#ff0000".into());
        picker.open = true;
        Self {
            context: egui::Context::default(),
            picker,
            locale,
            appearance: Appearance::new(&theme).unwrap(),
            value: "#ff0000".into(),
            time: 0.0,
            frame_time: FRAME_TIME,
            outside_focus: None,
            left: 0.0,
        }
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> Vec<String> {
        self.draw(events).0
    }

    fn draw(&mut self, events: Vec<egui::Event>) -> (Vec<String>, egui::FullOutput) {
        self.time += self.frame_time;
        let mut changes = Vec::new();
        let mut output = self.context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(SCREEN[0], SCREEN[1]),
                )),
                time: Some(self.time),
                events,
                ..Default::default()
            },
            |ui| {
                if let Some(id) = self.outside_focus.take() {
                    ui.memory_mut(|memory| memory.request_focus(id));
                }
                let left = self.left;
                ui.horizontal(|ui| {
                    ui.add_space(left);
                    if let Some(value) = self.picker.show(
                        ui,
                        Id::new("synthetic-picker"),
                        &self.value,
                        &self.locale,
                        &self.appearance,
                    ) {
                        changes.push(value);
                    }
                });
            },
        );
        output.textures_delta.clear();
        if let Some(value) = changes.last() {
            self.value = value.clone();
        }
        (changes, output)
    }

    fn settle(&mut self) {
        self.frame(Vec::new());
        self.frame(Vec::new());
    }
}

fn pointer(position: Pos2, pressed: bool) -> Vec<egui::Event> {
    vec![
        egui::Event::PointerMoved(position),
        egui::Event::PointerButton {
            pos: position,
            button: PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

fn key(key: Key) -> Vec<egui::Event> {
    vec![
        egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        },
        egui::Event::Key {
            key,
            physical_key: Some(key),
            pressed: false,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        },
    ]
}

#[test]
fn native_theme_color_picker는_팝업_밖_클릭에도_hex_blur를_한번_적용한다() {
    const OUTSIDE_INSET: f32 = 5.0;
    let mut fixture = Fixture::new();
    fixture.settle();
    let input = fixture.picker.traces[3].unwrap().1.center();
    fixture.frame(pointer(input, true));
    fixture.frame(pointer(input, false));
    let mut select = key(Key::A);
    for event in &mut select {
        if let egui::Event::Key { modifiers, .. } = event {
            *modifiers = egui::Modifiers {
                command: true,
                mac_cmd: true,
                ..Default::default()
            };
        }
    }
    fixture.frame(select);
    fixture.frame(vec![egui::Event::Text("#244466".into())]);
    let outside = Pos2::new(SCREEN[0] - OUTSIDE_INSET, SCREEN[1] - OUTSIDE_INSET);
    fixture.outside_focus = Some(Id::new("synthetic-external-input"));
    let mut changes = fixture.frame(pointer(outside, true));
    changes.extend(fixture.frame(pointer(outside, false)));
    assert_eq!(changes, ["#244466"]);
    assert_eq!(fixture.value, "#244466");
    assert!(!fixture.picker.open);
    assert!(fixture.frame(Vec::new()).is_empty());
}

#[test]
fn native_theme_color_picker는_drag_단일commit과_keyboard_hex_blur를_연결한다() {
    let mut fixture = Fixture::new();
    fixture.settle();
    let square = fixture.picker.traces[1].unwrap().1;
    let sample = square.center();
    assert!(fixture.frame(pointer(sample, true)).is_empty());
    assert!(fixture.picker.drag.is_some());
    let moved = Pos2::new(square.right(), square.top());
    assert!(
        fixture
            .frame(vec![egui::Event::PointerMoved(moved)])
            .is_empty()
    );
    assert_eq!(fixture.value, "#ff0000");
    assert_eq!(fixture.frame(pointer(sample, false)), ["#804040"]);
    assert!(fixture.picker.drag.is_none());
    assert!(fixture.frame(pointer(sample, false)).is_empty());
    fixture.settle();
    assert_eq!(fixture.frame(key(Key::Home)), ["#000000"]);
    fixture.settle();
    assert_eq!(fixture.frame(key(Key::End)), ["#ffffff"]);
    let hue = fixture.picker.traces[2].unwrap().1;
    assert!(fixture.frame(pointer(hue.center(), true)).is_empty());
    assert!(fixture.frame(vec![egui::Event::PointerGone]).is_empty());
    assert!(fixture.picker.drag.is_none());
    assert!(fixture.frame(pointer(hue.center(), false)).is_empty());
    fixture.picker.open = false;
    fixture.settle();
    fixture.picker.open = true;
    fixture.settle();
    let input = fixture.picker.traces[3].unwrap().1.center();
    fixture.frame(pointer(input, true));
    fixture.frame(pointer(input, false));
    let mut select = key(Key::A);
    for event in &mut select {
        if let egui::Event::Key { modifiers, .. } = event {
            *modifiers = egui::Modifiers {
                command: true,
                mac_cmd: true,
                ..Default::default()
            };
        }
    }
    fixture.frame(select);
    fixture.frame(vec![egui::Event::Text("#AbC12380".into())]);
    assert!(fixture.frame(key(Key::Enter)).is_empty());
    assert_eq!(fixture.value, "#ffffff");
    let square = fixture.picker.traces[1].unwrap().1;
    assert_eq!(fixture.frame(pointer(square.center(), true)), ["#abc12380"]);
    assert!(!fixture.picker.hex_error);
    fixture.picker.open = false;
    fixture.frame(Vec::new());
    assert!(fixture.picker.drag.is_none());
}

fn node_rect(drawing: &egui::FullOutput, label: &str) -> Option<Rect> {
    drawing
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.job.text == label => {
                Some(text.galley.rect.translate(text.pos.to_vec2()))
            }
            _ => None,
        })
}

#[test]
fn 색_값의_이름_글을_누르면_원본_label처럼_입력이_초점을_받는다() {
    let mut fixture = Fixture::new();
    fixture.settle();
    let label = message(&fixture.locale, "themeEditor.colorValuePlaceholder", &[]);
    let drawing = fixture.draw(Vec::new()).1;
    let label = node_rect(&drawing, &label).expect("the color value label");
    let input = fixture.picker.traces[3].unwrap().0;
    fixture.frame(pointer(label.center(), true));
    fixture.frame(pointer(label.center(), false));
    fixture.frame(Vec::new());
    assert_eq!(
        fixture.context.memory(|memory| memory.focused()),
        Some(input)
    );
}

#[test]
fn 색_선택기는_원본_popover처럼_커지며_나타나고_작아지며_사라지고_동작_줄이기에서는_바로_바뀐다() {
    const CLOSED_FRAMES: usize = 4;
    let frame_of = |fixture: &Fixture, drawing: &egui::FullOutput| {
        let tokens = crate::ui_tokens::Tokens::resolve(&fixture.context);
        let mut pending = drawing
            .shapes
            .iter()
            .map(|clipped| &clipped.shape)
            .collect::<Vec<_>>();
        while let Some(shape) = pending.pop() {
            match shape {
                egui::Shape::Vec(shapes) => pending.extend(shapes),
                egui::Shape::Rect(rect)
                    if rect.blur_width == 0.0
                        && rect.stroke.width > 0.0
                        && rect.rect.height() > SQUARE_SIZE
                        && rect.fill.a() > 0 =>
                {
                    return Some((
                        f32::from(rect.fill.a()) / f32::from(tokens.popover.a()),
                        rect.rect.width(),
                    ));
                }
                _ => (),
            }
        }
        None
    };
    for is_reduced in [false, true] {
        let mut fixture = Fixture::new();
        fixture.frame_time = FINE_FRAME;
        fixture.picker.open = false;
        crate::css_motion::set_reduced_motion(&fixture.context, is_reduced);
        fixture.settle();
        let trigger = fixture.picker.traces[0].unwrap().1.center();
        fixture.frame(pointer(trigger, true));
        fixture.frame(pointer(trigger, false));
        assert!(fixture.picker.open);
        let drawing = fixture.draw(Vec::new()).1;
        let opening = frame_of(&fixture, &drawing).expect("the opening popover");
        for _ in 0..CLOSED_FRAMES {
            fixture.frame(Vec::new());
        }
        let drawing = fixture.draw(Vec::new()).1;
        let (opacity, width) = frame_of(&fixture, &drawing).expect("the open popover");
        assert_eq!(opacity, 1.0);
        fixture.frame(key(Key::Escape));
        assert!(!fixture.picker.open);
        let drawing = fixture.draw(Vec::new()).1;
        let closing = frame_of(&fixture, &drawing);
        if is_reduced {
            assert_eq!((opening, closing), ((1.0, width), None));
        } else {
            assert!(
                opening.0 < 1.0 && opening.1 < width && opening.1 > width * 0.95,
                "{opening:?} before {width}"
            );
            let closing = closing.expect("the closing popover");
            assert!(
                closing.0 < 1.0 && closing.1 < width && closing.1 > width * 0.95,
                "{closing:?} after {width}"
            );
        }
        for _ in 0..CLOSED_FRAMES {
            fixture.frame(Vec::new());
        }
        let drawing = fixture.draw(Vec::new()).1;
        assert_eq!(frame_of(&fixture, &drawing), None);
    }
}

#[test]
fn 닫히는_중에_다시_누른_색_버튼은_원본_popover처럼_다시_열리고_색_값_입력이_초점을_받는다() {
    let mut fixture = Fixture::new();
    fixture.settle();
    fixture.frame_time = FINE_FRAME;
    let trigger = fixture.picker.traces[0].unwrap().1.center();
    let mut states = Vec::new();
    for _ in 0..2 {
        fixture.frame(pointer(trigger, true));
        fixture.frame(pointer(trigger, false));
        states.push((fixture.picker.open, fixture.picker.motion.is_some()));
    }
    fixture.settle();
    assert_eq!(states, [(false, true), (true, true)]);
    assert!(fixture.picker.open);
    assert_eq!(
        fixture.context.memory(|memory| memory.focused()),
        Some(fixture.picker.traces[3].unwrap().0)
    );
}

const POPOVER_WIDTH: f32 = 208.0;
const POPOVER_INSET: f32 = 17.0;
const POPOVER_CONTENT: f32 = 174.0;
const LABEL_LINE: f32 = 16.5;
const LABEL_SIZE: f32 = 11.0;
const LABEL_GAP: f32 = 4.0;
const HEX_HEIGHT: f32 = 26.0;
const HEX_INSET: f32 = 9.0;
const HEX_SIZE: f32 = 12.0;
const SPACE_Y: f32 = 12.0;
const SQUARE_THUMB: f32 = 12.0;
const HUE_THUMB: f32 = 14.0;
const PIXEL: f32 = 0.5;
const TRIGGER_LEFT: f32 = 200.0;

fn popover(drawing: &egui::FullOutput, fixture: &Fixture) -> egui::epaint::RectShape {
    let tokens = crate::ui_tokens::Tokens::resolve(&fixture.context);
    crate::settings_view::paint_probe::boxes(drawing)
        .into_iter()
        .find(|shape| {
            shape.blur_width == 0.0
                && shape.fill == tokens.popover
                && shape.rect.height() > SQUARE_SIZE
        })
        .expect("the popover")
}

#[test]
fn 색_버튼과_견본은_원본_rounded_sm과_rounded_xs이고_popover는_버튼_가운데에_208px로_열린다() {
    let mut fixture = Fixture::new();
    fixture.left = TRIGGER_LEFT;
    fixture.settle();
    let drawing = fixture.draw(Vec::new()).1;
    let trigger = fixture.picker.traces[0].unwrap().1;
    let shape = crate::settings_view::paint_probe::bordered(&drawing, trigger);
    assert_eq!(shape.corner_radius, egui::CornerRadius::same(4));
    let swatch = crate::settings_view::paint_probe::boxes(&drawing)
        .into_iter()
        .find(|shape| shape.rect.size() == egui::vec2(SWATCH_SIZE, SWATCH_SIZE))
        .expect("the swatch");
    assert_eq!(swatch.corner_radius, egui::CornerRadius::same(2));
    let popover = popover(&drawing, &fixture).rect;
    assert!(
        (popover.center().x - trigger.center().x).abs() <= PIXEL,
        "{popover:?} {trigger:?}"
    );
    assert_eq!(popover.width(), POPOVER_WIDTH);
    for index in [1, 2, 3] {
        let part = fixture.picker.traces[index].unwrap().1;
        assert_eq!(part.width(), POPOVER_CONTENT, "{index}");
        assert_eq!(part.left(), popover.left() + POPOVER_INSET, "{index}");
    }
}

#[test]
fn 색_값_입력은_원본_font_mono_text_xs처럼_26px이고_이름과_4px_떨어지며_오류면_테두리가_빨갛다() {
    let mut fixture = Fixture::new();
    fixture.settle();
    let drawing = fixture.draw(Vec::new()).1;
    let probe = |drawing: &egui::FullOutput, value: &str, area: Rect| {
        crate::settings_view::paint_probe::text_in(drawing, value, area)
    };
    let hue = fixture.picker.traces[2].unwrap().1;
    let input = fixture.picker.traces[3].unwrap().1;
    let name = message(&fixture.locale, "themeEditor.colorValuePlaceholder", &[]);
    let name = probe(
        &drawing,
        &name,
        Rect::everything_below(hue.bottom()).intersect(Rect::everything_above(input.top())),
    );
    assert_eq!(name.format().font_id.size, LABEL_SIZE);
    assert_eq!(name.format().line_height, Some(LABEL_LINE));
    assert!((name.rect.top() - hue.bottom() - SPACE_Y).abs() <= PIXEL);
    let input_top = hue.bottom() + SPACE_Y + LABEL_LINE + LABEL_GAP;
    assert!((input.top() - input_top).abs() <= PIXEL, "{input:?}");
    assert_eq!(input.height(), HEX_HEIGHT);
    let value = probe(&drawing, "#ff0000", input);
    assert_eq!(value.format().font_id, egui::FontId::monospace(HEX_SIZE));
    assert_eq!(value.rect.left(), input.left() + HEX_INSET);
    let border =
        |drawing: &egui::FullOutput| crate::settings_view::paint_probe::bordered(drawing, input);
    assert_eq!(border(&drawing).corner_radius, egui::CornerRadius::same(4));
    assert_eq!(
        border(&drawing).stroke.color,
        fixture.appearance.input_border
    );
    fixture.frame(pointer(input.center(), true));
    fixture.frame(pointer(input.center(), false));
    let drawing = fixture.draw(Vec::new()).1;
    assert_eq!(border(&drawing).stroke.color, fixture.appearance.focus);
    fixture.frame(vec![egui::Event::Text("zz".into())]);
    fixture.outside_focus = Some(Id::new("synthetic-external-input"));
    fixture.frame(Vec::new());
    let drawing = fixture.draw(Vec::new()).1;
    assert!(fixture.picker.hex_error);
    assert_eq!(border(&drawing).stroke.color, fixture.appearance.error);
    let error = message(&fixture.locale, "themeEditor.invalidColor", &[]);
    let error = crate::settings_view::paint_probe::text(&drawing, &error);
    assert_eq!(error.format().font_id.size, LABEL_SIZE);
    assert_eq!(error.format().line_height, Some(LABEL_LINE));
    assert_eq!(error.color, fixture.appearance.error);
    assert!((error.rect.top() - input.bottom() - LABEL_GAP).abs() <= PIXEL);
}

#[test]
fn 채도_상자와_색상_막대는_원본처럼_모서리가_둥글고_손잡이는_지름_12와_14에_그림자가_있다() {
    let mut fixture = Fixture::new();
    fixture.settle();
    let drawing = fixture.draw(Vec::new()).1;
    let square = fixture.picker.traces[1].unwrap().1;
    let hue = fixture.picker.traces[2].unwrap().1;
    assert_eq!((square.height(), hue.height()), (SQUARE_SIZE, HUE_HEIGHT));
    let meshes = crate::settings_view::paint_probe::meshes(&drawing);
    let popover = crate::ui_tokens::Tokens::resolve(&fixture.context).popover;
    for (area, radius) in [(square, 4.0), (hue, HUE_HEIGHT * HALF)] {
        for corner in [
            area.left_top(),
            area.right_top(),
            area.right_bottom(),
            area.left_bottom(),
        ] {
            let mask = meshes
                .iter()
                .find(|mesh| {
                    mesh.vertices
                        .iter()
                        .any(|vertex| vertex.pos == corner && vertex.color == popover)
                })
                .expect("the rounded corner");
            let center = area.shrink(radius).clamp(corner);
            let nearest = mask
                .vertices
                .iter()
                .filter(|vertex| vertex.color == popover)
                .map(|vertex| vertex.pos.distance(center))
                .fold(f32::INFINITY, f32::min);
            assert!(
                (nearest - radius - PIXEL).abs() < 0.01,
                "{corner:?} {nearest} {radius}"
            );
        }
    }
    let circles = crate::settings_view::paint_probe::shapes(&drawing)
        .into_iter()
        .filter_map(|shape| match shape {
            egui::Shape::Circle(circle) => Some(circle),
            _ => None,
        })
        .collect::<Vec<_>>();
    for (center, diameter) in [
        (Pos2::new(square.right(), square.top()), SQUARE_THUMB),
        (Pos2::new(hue.left(), hue.center().y), HUE_THUMB),
    ] {
        let ring = circles
            .iter()
            .find(|circle| {
                circle.stroke.color == fixture.appearance.border && circle.center == center
            })
            .expect("the thumb");
        assert_eq!(ring.stroke.width, THUMB_STROKE);
        assert_eq!((ring.radius + ring.stroke.width * HALF) * 2.0, diameter);
        assert!(
            circles.iter().any(|circle| circle.center.x == center.x
                && circle.center.y > center.y
                && circle.radius > ring.radius),
            "the shadow of the thumb"
        );
    }
}

#[test]
fn 열면_골라_둔_색_값은_원본처럼_글자색을_바꾸지_않는다() {
    let mut fixture = Fixture::new();
    fixture.picker.open = false;
    fixture.settle();
    let trigger = fixture.picker.traces[0].unwrap().1.center();
    fixture.frame(pointer(trigger, true));
    fixture.frame(pointer(trigger, false));
    fixture.settle();
    let drawing = fixture.draw(Vec::new()).1;
    let (id, input) = fixture.picker.traces[3].unwrap();
    let state = egui::TextEdit::load_state(&fixture.context, id).unwrap();
    assert!(!state.cursor.char_range().unwrap().is_empty());
    let value = crate::settings_view::paint_probe::text_in(&drawing, "#ff0000", input);
    assert_eq!(value.color, fixture.appearance.foreground);
}
