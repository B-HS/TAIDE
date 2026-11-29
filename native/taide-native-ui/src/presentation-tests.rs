use super::*;

const PREVIOUS_EGUI_BODY_SIZE: f32 = 12.5;
const CSS_BODY_SIZE: f32 = 13.0;

#[test]
fn apply_text_styles는_모든_테마_style의_body를_원본_본문_13px_비례_글꼴로_둔다() {
    let context = egui::Context::default();
    context.all_styles_mut(|style| {
        style.text_styles.insert(
            egui::TextStyle::Body,
            FontId::monospace(PREVIOUS_EGUI_BODY_SIZE),
        );
    });
    let heading = context.global_style().text_styles[&egui::TextStyle::Heading].clone();

    apply_text_styles(&context);

    assert_eq!(BODY_FONT_SIZE, CSS_BODY_SIZE);
    for theme in [egui::Theme::Dark, egui::Theme::Light] {
        let style = context.style_of(theme);
        assert_eq!(
            style.text_styles[&egui::TextStyle::Body],
            FontId::proportional(CSS_BODY_SIZE)
        );
        assert_eq!(style.text_styles[&egui::TextStyle::Heading], heading);
    }
    let visuals = Visuals::light();
    apply_visuals(&context, &visuals);
    assert_eq!(
        context.global_style().text_styles[&egui::TextStyle::Body],
        FontId::proportional(CSS_BODY_SIZE)
    );
}
