use eframe::egui::{Pos2, RawInput, Sense};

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

fn frame(is_expanded: bool) -> (egui::FullOutput, Recorder) {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut icons = Recorder::default();
    let (file_icon, _) = crate::problems_icons::file(NAME);
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                egui::vec2(SCREEN[0], SCREEN[1]),
            )),
            ..Default::default()
        },
        |ui| {
            let response = ui.interact(ROW, egui::Id::new("group"), Sense::click());
            describe(ui, &response, LABEL, is_expanded);
            paint(
                ui,
                ROW,
                &Header {
                    name: NAME,
                    path: PATH,
                    count: COUNT,
                    is_expanded,
                    file_icon,
                    file_color: Color32::YELLOW,
                },
                &Colors {
                    foreground: Color32::WHITE,
                    muted: Color32::GRAY,
                },
                &mut icons,
            )
            .unwrap();
        },
    );
    output.textures_delta.clear();
    (output, icons)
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

#[test]
fn 머리는_chevron_파일아이콘_이름_경로를_4px_간격으로_두고_개수를_오른쪽_끝에_그린다() {
    let (output, icons) = frame(false);
    let [
        (chevron, chevron_glyph, chevron_color, angle),
        (file, _, file_color, _),
    ] = icons.0[..]
    else {
        panic!("{:?}", icons.0);
    };
    assert_eq!(chevron_glyph, Glyph::ChevronRight);
    assert_eq!(chevron_color, Color32::WHITE);
    assert_eq!(angle, 0.0);
    assert!((chevron.width() - CHEVRON_SIZE).abs() < TOLERANCE);
    assert!((chevron.left() - ROW.left()).abs() < TOLERANCE);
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
    assert!((count.right() - ROW.right()).abs() < TOLERANCE, "{count:?}");
    assert!((name.center().y - ROW.center().y).abs() < TOLERANCE);
}

#[test]
fn 펼친_머리는_chevron을_90도_돌리고_accesskit에_펼침과_라벨을_알린다() {
    for is_expanded in [false, true] {
        let (output, icons) = frame(is_expanded);
        let angle = icons.0[0].3;
        let expected = if is_expanded {
            std::f32::consts::FRAC_PI_2
        } else {
            0.0
        };
        assert_eq!(angle, expected);
        let node = output
            .platform_output
            .accesskit_update
            .as_ref()
            .unwrap()
            .nodes
            .iter()
            .find(|(_, node)| node.label() == Some(LABEL))
            .map(|(_, node)| node.clone())
            .expect("header node");
        assert_eq!(node.role(), egui::accesskit::Role::Button);
        assert_eq!(node.is_expanded(), Some(is_expanded));
    }
}
