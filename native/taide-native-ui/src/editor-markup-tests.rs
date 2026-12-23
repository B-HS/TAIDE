use super::*;

const LINE_HEIGHT: f32 = 20.0;
const FONT_SIZE: f32 = 13.0;
const LAYOUT_PASSES: usize = 2;

struct Links;

impl Provider for Links {
    fn open_link(&mut self, _: &Ui, _: &str) -> bool {
        false
    }
}

fn appearance() -> EditorAppearance {
    EditorAppearance {
        font: FontId::monospace(FONT_SIZE),
        line_height: LINE_HEIGHT,
        horizontal_padding: 0.0,
        background: Color32::BLACK,
        foreground: Color32::WHITE,
        muted: Color32::GRAY,
        selection: Color32::BLUE,
        cursor: Color32::WHITE,
        current_line: Color32::TRANSPARENT,
        line_numbers: false,
        indent: "    ".into(),
    }
}

fn colors() -> Colors {
    Colors {
        background: Color32::BLACK,
        foreground: Color32::WHITE,
        border: Color32::GRAY,
        highlight: Color32::YELLOW,
        link: Color32::LIGHT_BLUE,
        code_background: Color32::RED,
        shadow: Color32::BLACK,
    }
}

fn paint(blocks: Vec<Block>) -> egui::FullOutput {
    let context = egui::Context::default();
    let document = RichDocument { blocks };
    let mut output = egui::FullOutput::default();
    for _ in 0..LAYOUT_PASSES {
        output = context.run_ui(egui::RawInput::default(), |ui| {
            show(ui, &document, &appearance(), colors(), &mut Links);
        });
        output.textures_delta.clear();
    }
    output
}

#[test]
fn 문서의_문단과_코드_블록은_원본_css처럼_줄_상자의_세로_가운데에_놓이고_코드_블록에는_배경이_없다()
{
    let output = paint(vec![
        Block::Code {
            language: "typescript".into(),
            text: "const first = 1;\nconst second = 2;".into(),
            style: Default::default(),
        },
        Block::Paragraph(vec![Inline::Text(Span {
            text: "Returns the length.".into(),
            ..Default::default()
        })]),
    ]);
    let texts = output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) => Some(text.galley.rect.height()),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(texts, [LINE_HEIGHT * 2.0, LINE_HEIGHT]);
    let findings = crate::button_audit::line_box_findings(&output, egui::Rect::EVERYTHING);
    assert!(findings.is_empty(), "{findings:#?}");
    assert!(!output.shapes.iter().any(
        |shape| matches!(&shape.shape, egui::Shape::Rect(rect) if rect.fill == colors().code_background)
    ));
}
