use egui::{Event, Key, Modifiers, PointerButton, Pos2, RawInput};

use super::*;

const SCREEN: [f32; 2] = [400.0, 100.0];
const ROW: Rect = Rect {
    min: Pos2::new(8.0, 10.0),
    max: Pos2::new(392.0, 30.0),
};
const NAME: &str = "main.rs";
const PATH: &str = "src/main.rs";
const COUNT: usize = 12;
const LABEL: &str = "main.rs src/main.rs 12";
const SELECT_LABEL: &str = "Select src/main.rs";
const HOVER: Color32 = Color32::DARK_BLUE;
const FOCUS: Color32 = Color32::LIGHT_BLUE;
const OUTSIDE: Pos2 = Pos2::new(200.0, 80.0);
const TOLERANCE: f32 = 0.5;

#[derive(Default)]
struct Recorder(Vec<(Rect, Glyph, Color32, f32)>);

impl PaintIcon<Glyph> for Recorder {
    fn paint(
        &mut self,
        _: &Ui,
        rect: Rect,
        icon: Glyph,
        color: Color32,
        angle: f32,
    ) -> AppResult<()> {
        self.0.push((rect, icon, color, angle));
        Ok(())
    }
}

struct Harness {
    context: egui::Context,
    icons: Recorder,
    output: Output,
    remaining: Vec<Event>,
    is_expanded: bool,
    selection: Option<bool>,
}

impl Harness {
    fn new(is_expanded: bool, selection: Option<bool>) -> Self {
        let context = egui::Context::default();
        context.enable_accesskit();
        Self {
            context,
            icons: Recorder::default(),
            output: Output::default(),
            remaining: Vec::new(),
            is_expanded,
            selection,
        }
    }

    fn frame(&mut self, events: Vec<Event>) -> egui::FullOutput {
        self.icons.0.clear();
        let (file_icon, _) = crate::icons::glyphs::file(NAME);
        let Self {
            context,
            icons,
            output,
            remaining,
            is_expanded,
            selection,
        } = self;
        let mut full = context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(
                    Pos2::ZERO,
                    egui::vec2(SCREEN[0], SCREEN[1]),
                )),
                events,
                ..Default::default()
            },
            |ui| {
                let mut inputs = ActivationInputs::new(ui);
                *output = show(
                    ui,
                    &mut inputs,
                    &Row {
                        rect: ROW,
                        id: Id::new("group"),
                        label: LABEL,
                        header: Header {
                            name: NAME,
                            path: PATH,
                            count: COUNT,
                            is_expanded: *is_expanded,
                            file_icon,
                            file_color: Color32::YELLOW,
                        },
                        selection: selection.map(|is_selected| Selection {
                            is_selected,
                            label: SELECT_LABEL,
                        }),
                    },
                    &Colors {
                        foreground: Color32::WHITE,
                        muted: Color32::GRAY,
                        hover: HOVER,
                        focus: FOCUS,
                    },
                    icons,
                )
                .unwrap();
                *remaining = ui.input(|input| input.events.clone());
            },
        );
        full.textures_delta.clear();
        full
    }

    fn focus(&mut self, id: Id) {
        self.frame(Vec::new());
        self.context.memory_mut(|memory| memory.request_focus(id));
        self.frame(Vec::new());
    }
}

fn key(key: Key, pressed: bool, repeat: bool) -> Event {
    Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat,
        modifiers: Modifiers::NONE,
    }
}

fn click(position: Pos2) -> Vec<Event> {
    [true, false]
        .map(|pressed| Event::PointerButton {
            pos: position,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        })
        .into_iter()
        .collect()
}

fn text_box(output: &egui::FullOutput, needle: &str) -> Rect {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == needle => {
                Some(text.galley.rect.translate(text.pos.to_vec2()))
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{needle}"))
}

fn node(output: &egui::FullOutput, label: &str) -> egui::accesskit::Node {
    output
        .platform_output
        .accesskit_update
        .as_ref()
        .unwrap()
        .nodes
        .iter()
        .find(|(_, node)| node.label() == Some(label))
        .map(|(_, node)| node.clone())
        .unwrap_or_else(|| panic!("{label}"))
}

fn has_hover_fill(output: &egui::FullOutput) -> bool {
    output.shapes.iter().any(|clipped| {
        matches!(&clipped.shape, egui::Shape::Rect(rect) if rect.fill == HOVER && rect.rect == ROW)
    })
}

#[test]
fn 머리는_chevron_파일아이콘_이름_경로를_4px_간격으로_두고_개수를_오른쪽_끝에_그린다() {
    let mut harness = Harness::new(false, None);
    let output = harness.frame(Vec::new());
    let [
        (chevron, chevron_glyph, chevron_color, angle),
        (file, _, file_color, _),
    ] = harness.icons.0[..]
    else {
        panic!("{:?}", harness.icons.0);
    };
    assert_eq!(chevron_glyph, Glyph::ChevronRight);
    assert_eq!(chevron_color, Color32::WHITE);
    assert_eq!(angle, 0.0);
    assert!((chevron.width() - CHEVRON_SIZE).abs() < TOLERANCE);
    assert!((chevron.left() - (ROW.left() + ROW_PADDING)).abs() < TOLERANCE);
    assert!((file.width() - FILE_ICON_SIZE).abs() < TOLERANCE);
    assert!((file.left() - (chevron.right() + GAP)).abs() < TOLERANCE);
    assert_eq!(file_color, Color32::YELLOW);
    let name = text_box(&output, NAME);
    let path = text_box(&output, PATH);
    let count = text_box(&output, &COUNT.to_string());
    assert!(
        (name.left() - (file.right() + GAP)).abs() < TOLERANCE,
        "{name:?}"
    );
    assert!(
        (path.left() - (name.right() + GAP)).abs() < TOLERANCE,
        "{path:?}"
    );
    assert!(
        (count.right() - (ROW.right() - ROW_PADDING)).abs() < TOLERANCE,
        "{count:?}"
    );
    assert!((name.center().y - ROW.center().y).abs() < TOLERANCE);
}

#[test]
fn 펼친_머리는_chevron을_90도_돌리고_accesskit에_펼침과_라벨을_알린다() {
    for is_expanded in [false, true] {
        let mut harness = Harness::new(is_expanded, None);
        let output = harness.frame(Vec::new());
        let angle = harness.icons.0[0].3;
        let expected = if is_expanded {
            std::f32::consts::FRAC_PI_2
        } else {
            0.0
        };
        assert_eq!(angle, expected);
        let node = node(&output, LABEL);
        assert_eq!(node.role(), egui::accesskit::Role::Button);
        assert_eq!(node.is_expanded(), Some(is_expanded));
    }
}

#[test]
fn 선택_가능한_머리는_pl_2_뒤에_checkbox를_두고_본문을_pl_1로_시작하며_클릭이_선택만_바꾼다() {
    let mut harness = Harness::new(false, Some(true));
    let output = harness.frame(Vec::new());
    let checkbox = node(&output, SELECT_LABEL);
    assert_eq!(checkbox.role(), egui::accesskit::Role::CheckBox);
    assert_eq!(checkbox.toggled(), Some(egui::accesskit::Toggled::True));
    let bounds = checkbox.bounds().expect("checkbox bounds");
    assert!((bounds.x0 as f32 - (ROW.left() + ROW_PADDING)).abs() < TOLERANCE);
    assert!(((bounds.x1 - bounds.x0) as f32 - CHECKBOX_SIZE).abs() < TOLERANCE);
    let chevron = harness.icons.0[0].0;
    assert!(
        (chevron.left() - (bounds.x1 as f32 + SELECTABLE_BODY_PADDING)).abs() < TOLERANCE,
        "{chevron:?}"
    );
    let body = node(&output, LABEL).bounds().expect("body bounds");
    assert!((body.x0 - bounds.x1).abs() < f64::from(TOLERANCE));
    let center = Pos2::new(
        ((bounds.x0 + bounds.x1) / 2.0) as f32,
        ((bounds.y0 + bounds.y1) / 2.0) as f32,
    );
    harness.frame(vec![Event::PointerMoved(center)]);
    harness.frame(click(center));
    assert_eq!(harness.output.selections.len(), 1);
    assert!(harness.output.toggles.is_empty());
    harness.frame(click(ROW.center()));
    assert!(harness.output.selections.is_empty());
    assert_eq!(harness.output.toggles.len(), 1);
}

#[test]
fn 행_hover에만_explorer_item_hover_배경을_그리고_본문의_키보드_초점은_본문_둘레의_1px_테두리로_그린다()
 {
    let mut harness = Harness::new(false, Some(true));
    assert!(!has_hover_fill(
        &harness.frame(vec![Event::PointerMoved(OUTSIDE)])
    ));
    assert!(has_hover_fill(
        &harness.frame(vec![Event::PointerMoved(ROW.center())])
    ));
    let mut harness = Harness::new(false, Some(true));
    harness.focus(Id::new("group"));
    let focused = harness.frame(Vec::new());
    assert!(!has_hover_fill(&focused));
    let body = node(&focused, LABEL).bounds().expect("body bounds");
    let outlines = focused
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(shape)
                if shape.stroke == egui::Stroke::new(1.0, FOCUS)
                    && shape.fill == Color32::TRANSPARENT =>
            {
                Some(shape.rect.x_range())
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        outlines,
        [egui::Rangef::new(body.x0 as f32, body.x1 as f32)]
    );
}

#[test]
fn 본문은_enter와_반복_아닌_space_누름마다_입력_순서대로_펼침을_바꾸고_키를_소비한다() {
    let mut harness = Harness::new(false, None);
    harness.focus(Id::new("group"));
    harness.frame(vec![
        key(Key::Enter, true, false),
        key(Key::Space, true, false),
        key(Key::Space, true, true),
        key(Key::Space, false, false),
        key(Key::Enter, true, true),
        key(Key::A, true, false),
    ]);
    assert_eq!(harness.output.toggles, vec![0, 1, 4]);
    assert!(harness.output.selections.is_empty());
    assert_eq!(harness.remaining, vec![key(Key::A, true, false)]);
}

#[test]
fn 머리의_글은_원본_text_xs_16px_줄_상자를_행_세로_가운데에_두고_개수는_tabular_nums처럼_숫자마다_0의_폭을_쓴다()
 {
    let mut harness = Harness::new(false, None);
    let output = harness.frame(Vec::new());
    for text in [NAME, PATH, &COUNT.to_string()] {
        let line = text_box(&output, text);
        assert_eq!(line.height(), 16.0, "{text}");
        assert_eq!(line.center().y, ROW.center().y, "{text}");
    }
    let area = Rect::from_min_size(Pos2::ZERO, egui::vec2(SCREEN[0], SCREEN[1]));
    assert_eq!(
        crate::button_audit::line_box_findings(&output, area),
        Vec::<String>::new()
    );
    let zero = harness.context.fonts_mut(|fonts| {
        fonts
            .layout_no_wrap("0".into(), FontId::proportional(TEXT_SIZE), Color32::WHITE)
            .size()
            .x
    });
    let width = text_box(&output, &COUNT.to_string()).width();
    assert!(
        (width - zero * 2.0).abs() < 0.05,
        "{width} for two of {zero}"
    );
}
