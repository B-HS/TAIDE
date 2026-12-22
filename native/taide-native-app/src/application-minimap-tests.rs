use super::*;
use crate::application::inlay_hints_tests::{
    body_view, fixture_with_language_and_setup, key, paint,
};
use std::time::{Duration, Instant};

const CONTENT_CHANGE_DELAY: Duration = Duration::from_millis(250);

const TEXT: &str =
    "// MARK: - Foo\nconst a = \"MARK: X\";\n//#region Bar\nfunction b() {}\n//#endregion\n";
const SETTLE_DEADLINE: Duration = Duration::from_secs(10);
const SECTION_HEADER_FONT_SIZE: f32 = 9.0;
const FOLD_BACKGROUND_OPACITY: f32 = 0.3;
const MINIMAP_ROW_OPACITY: f32 = 0.5;
const MINIMAP_CANVAS_OPACITY: f32 = 0.9;

fn minimap_texts(output: &egui::FullOutput) -> Vec<(String, f32)> {
    output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text)
                if text.galley.job.sections.first().is_some_and(|section| {
                    section.format.font_id == egui::FontId::proportional(SECTION_HEADER_FONT_SIZE)
                }) =>
            {
                Some((text.galley.text().to_owned(), text.pos.y))
            }
            _ => None,
        })
        .collect()
}

fn names(texts: &[(String, f32)]) -> Vec<&str> {
    texts.iter().map(|(text, _)| text.as_str()).collect()
}

fn settle(
    application: &mut NativeApplication,
    context: &egui::Context,
    count: usize,
) -> Vec<(String, f32)> {
    let started = Instant::now();
    let mut texts = Vec::new();
    while started.elapsed() < SETTLE_DEADLINE {
        eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
        texts = minimap_texts(&paint(application, context, Vec::new()));
        if texts.len() >= count {
            break;
        }
        crate::idle_step::idle(context);
    }
    texts
}

#[test]
fn 실제_app_ts_파일의_mark와_region은_미니맵_section_header로_그리고_문자열_안_mark는_숨긴다() {
    #[cfg(target_os = "macos")]
    let _turn = crate::editor_typescript::tests::exclusive_engine_test();
    let mut fixture = fixture_with_language_and_setup(TEXT, "ts", |application, path, _, _| {
        application
            .preview_state
            .open_with
            .set(path.into(), crate::open_with::Mode::Editor);
        application
            .editor_state
            .editor_syntax
            .restart_without_line_time_limit(&application.services.tasks);
    });
    let context = fixture.context.clone();
    let tab = fixture.tab.clone();
    let application = fixture.application.as_mut().unwrap();
    let texts = settle(application, &context, 2);
    assert_eq!(names(&texts), vec!["Foo", "Bar"]);
    let foo_y = texts[0].1;
    let path = fixture.path.clone();
    let view = body_view(application, &path, &fixture.tab);
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    paint(application, &context, Vec::new());
    paint(
        application,
        &context,
        vec![egui::Event::Text("// MARK: Q".into())],
    );
    paint(
        application,
        &context,
        key(egui::Key::Enter, egui::Modifiers::NONE),
    );
    let edited = Instant::now();
    let moved = minimap_texts(&paint(application, &context, Vec::new()));
    assert!(
        moved
            .iter()
            .filter(|(text, _)| text == "Foo")
            .all(|(_, y)| *y > foo_y)
    );
    let texts = settle(application, &context, 3);
    assert!(edited.elapsed() >= CONTENT_CHANGE_DELAY);
    assert_eq!(names(&texts), vec!["Q", "Foo", "Bar"]);

    let fold_background = application
        .editor
        .appearance
        .selection
        .gamma_multiply(FOLD_BACKGROUND_OPACITY)
        .gamma_multiply(MINIMAP_ROW_OPACITY * MINIMAP_CANVAS_OPACITY);
    let fold_rects = |output: &egui::FullOutput| {
        output
            .shapes
            .iter()
            .filter(|shape| {
                matches!(&shape.shape, egui::Shape::Rect(rect) if rect.fill == fold_background)
            })
            .count()
    };
    assert_eq!(fold_rects(&paint(application, &context, Vec::new())), 0);
    application
        .editor_state
        .fold_commands
        .push((tab, FoldCommand::FoldAll));
    paint(application, &context, Vec::new());
    assert!(fold_rects(&paint(application, &context, Vec::new())) >= 1);
}
