use std::collections::HashMap;
use std::path::PathBuf;

use eframe::egui;
use taide_model::ids::TabId;
use taide_model::layout::{PaneNode, Tab, TabKind};
use taide_native_ui::button_audit;
use taide_native_ui::commands::ShellMutation;
use taide_native_ui::presentation;
use taide_native_ui::ui_tokens::Tokens;

use crate::application::inlay_hints_tests::{
    Fixture, fixture_with_view_state_and_setup, paint, wait,
};

const TEXT: &str = "class\n  body\nend";
const DRAFT_LINES: usize = 200;
const SHORT_DRAFT: &str = "draft line one\ndraft line two";
const ORIGINAL_SCROLLBAR_SIZE: f32 = 10.0;
const ORIGINAL_SCROLLBAR_THUMB_RADIUS: u8 = 5;
const ORIGINAL_PRE_PADDING_X: f32 = 12.0;
const ORIGINAL_PRE_PADDING_Y: f32 = 8.0;
const ORIGINAL_BAND_HEIGHT: f32 = 36.0;
const ORIGINAL_BAND_PADDING_X: f32 = 12.0;
const ORIGINAL_BAND_ALPHA: f32 = 0.15;
const ORIGINAL_BAND_GAP: f32 = 8.0;
const ORIGINAL_ICON_SIZE: f32 = 14.0;
const ORIGINAL_XS_BUTTON_HEIGHT: f32 = 24.0;
const ORIGINAL_TEXT_XS_SIZE: f32 = 12.0;
const ORIGINAL_TEXT_XS_LINE_HEIGHT: f32 = 16.0;
const WINDOW_RIGHT: f32 = 1000.0;
const TOLERANCE: f32 = 0.5;

fn long_draft() -> String {
    (0..DRAFT_LINES)
        .map(|line| format!("draft line {line}"))
        .collect::<Vec<_>>()
        .join("\n")
}

fn open_missing_draft(draft: String) -> Fixture {
    let tab = TabId::new();
    let shown = tab.clone();
    let mut fixture = fixture_with_view_state_and_setup(
        "--native-inlay-hints",
        false,
        |_, _, _| true,
        None,
        TEXT,
        |application, path, project, _| {
            let source = PathBuf::from(path).with_file_name("peek.rs");
            let services = application.services.clone();
            application
                .runtime
                .handle()
                .clone()
                .block_on(taide_runtime::file_actions::file_mirror_dirty(
                    &services.state,
                    &services.tasks,
                    project.clone(),
                    source.to_str().unwrap().into(),
                    draft.clone(),
                ))
                .unwrap();
            std::fs::remove_file(&source).unwrap();
            let mut layout = services.state.layouts.read()[project].clone();
            let PaneNode::Leaf { tabs, .. } = &mut layout.root else {
                panic!("expected fixture leaf")
            };
            tabs.push(Tab {
                id: tab.clone(),
                kind: TabKind::File {
                    path: source.to_str().unwrap().into(),
                },
                title: "peek.rs".into(),
                pinned: false,
                preview: false,
                dirty: true,
                view_state: None,
            });
            layout.revision += 1;
            taide_runtime::layout_actions::finish_mutation(
                services.events.as_ref(),
                &services.state,
                project,
                &mut layout,
            );
            services
                .state
                .layouts
                .write()
                .insert(project.clone(), layout.clone());
            application
                .controller
                .apply_layouts(HashMap::from([(project.clone(), layout)]));
        },
    );
    let peek_path = fixture.peek_path.clone();
    let context = fixture.context.clone();
    let application = fixture.application.as_mut().unwrap();
    application
        .controller
        .submit(ShellMutation::ActivateTab(shown))
        .unwrap();
    wait(
        application,
        &context,
        "missing draft shown",
        |application| {
            application
                .editor_state
                .missing_drafts
                .contains_key(&peek_path)
        },
    );
    fixture
}

fn text_line(
    output: &egui::FullOutput,
    text: &str,
) -> Option<(egui::Rect, egui::epaint::text::TextFormat, usize)> {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => Some((
                shape.galley.rect.translate(shape.pos.to_vec2()),
                shape.galley.job.sections[0].format.clone(),
                shape.galley.rows.len(),
            )),
            _ => None,
        })
}

#[test]
fn 실제_원본이_지워진_초안_보기가_넘치면_원본_pre_overflow_auto처럼_오른쪽_끝_10px_둥근_막대를_그린다()
 {
    let draft = long_draft();
    let mut fixture = open_missing_draft(draft.clone());
    let context = fixture.context.clone();
    let application = fixture.application.as_mut().unwrap();
    let output = paint(application, &context, Vec::new());
    let thumb_color = Tokens::resolve(&context).scrollbar_thumb;
    let (text, ..) = text_line(&output, &draft).expect("the draft text");
    let thumbs = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect)
                if rect.fill == thumb_color
                    && rect.rect.left() >= text.left()
                    && rect.rect.top() < text.bottom()
                    && rect.rect.bottom() > text.top() =>
            {
                Some(rect.clone())
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    let [thumb] = thumbs.as_slice() else {
        panic!("one vertical thumb beside the draft: {thumbs:?} {text:?}");
    };
    assert!(
        (thumb.rect.width() - ORIGINAL_SCROLLBAR_SIZE).abs() < TOLERANCE
            && (thumb.rect.right() - WINDOW_RIGHT).abs() < TOLERANCE
            && (thumb.rect.top() - (text.top() - ORIGINAL_PRE_PADDING_Y)).abs() < TOLERANCE,
        "the flex-1 pre puts its 10px bar on the right edge of the editor area, starting at the \
         top of its padding box, py-2 above the draft: {thumb:?} {text:?}"
    );
    assert!(
        text.right() <= thumb.rect.left() - ORIGINAL_PRE_PADDING_X + TOLERANCE,
        "the draft lays out inside the px-3 padding left of the bar: {text:?} {thumb:?}"
    );
    assert_eq!(
        thumb.corner_radius,
        egui::CornerRadius::same(ORIGINAL_SCROLLBAR_THUMB_RADIUS)
    );
}

#[test]
fn 실제_원본이_지워진_초안_보기는_원본_editor_pane처럼_오류색_15퍼센트_띠_왼쪽에_14px_경고_아이콘과_text_xs_글을_두고_저장_버튼을_띠_오른쪽_끝_세로_가운데에_둔다()
 {
    let mut fixture = open_missing_draft(SHORT_DRAFT.into());
    let context = fixture.context.clone();
    context.enable_accesskit();
    let application = fixture.application.as_mut().unwrap();
    paint(application, &context, Vec::new());
    let output = paint(application, &context, Vec::new());
    let tokens = Tokens::resolve(&context);
    let error = tokens.destructive;
    let message = |key: &str| presentation::message(&application.locale, key, &[]);
    let band = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) if rect.fill == error.gamma_multiply(ORIGINAL_BAND_ALPHA) => {
                Some(rect.rect)
            }
            _ => None,
        });
    let Some(band) = band else {
        panic!(
            "no bg-status-error/15 band; texts {:?}",
            text_line(&output, &message("editor.sourceDeleted"))
        );
    };
    let mut failures = Vec::new();
    let mut measures = vec![("band height", band.height(), ORIGINAL_BAND_HEIGHT)];
    let icons = button_audit::content(&output, band)
        .into_iter()
        .filter(|content| content.kind == button_audit::Kind::Icon)
        .collect::<Vec<_>>();
    match icons.as_slice() {
        [icon] => {
            measures.extend([
                ("icon width", icon.rect.width(), ORIGINAL_ICON_SIZE),
                ("icon height", icon.rect.height(), ORIGINAL_ICON_SIZE),
                (
                    "icon left",
                    icon.rect.left(),
                    band.left() + ORIGINAL_BAND_PADDING_X,
                ),
                ("icon center y", icon.rect.center().y, band.center().y),
            ]);
            if icon.color != error {
                failures.push(format!("icon color {:?}, expected {error:?}", icon.color));
            }
            match text_line(&output, &message("editor.sourceDeleted")) {
                Some((text, format, rows)) => {
                    measures.extend([
                        (
                            "text left",
                            text.left(),
                            icon.rect.right() + ORIGINAL_BAND_GAP,
                        ),
                        ("text center y", text.center().y, band.center().y),
                        ("text size", format.font_id.size, ORIGINAL_TEXT_XS_SIZE),
                        (
                            "text line height",
                            text.height(),
                            ORIGINAL_TEXT_XS_LINE_HEIGHT * rows as f32,
                        ),
                    ]);
                    if format.color != error {
                        failures.push(format!("text color {:?}, expected {error:?}", format.color));
                    }
                }
                None => failures.push("no sourceDeleted text".into()),
            }
        }
        icons => failures.push(format!("one TriangleAlert icon in the band: {icons:?}")),
    }
    let buttons = button_audit::buttons(&output, band);
    failures.extend(button_audit::findings(&buttons, |_| true));
    match buttons
        .iter()
        .find(|button| button.label == message("editor.saveDraftAs"))
    {
        Some(button) => measures.extend([
            (
                "button height",
                button.rect.height(),
                ORIGINAL_XS_BUTTON_HEIGHT,
            ),
            (
                "button right",
                button.rect.right(),
                band.right() - ORIGINAL_BAND_PADDING_X,
            ),
            ("button center y", button.rect.center().y, band.center().y),
        ]),
        None => failures.push(format!("no save-as button in {buttons:#?}")),
    }
    match text_line(&output, SHORT_DRAFT) {
        Some((draft, format, rows)) => {
            measures.extend([
                (
                    "draft left",
                    draft.left(),
                    band.left() + ORIGINAL_PRE_PADDING_X,
                ),
                (
                    "draft top",
                    draft.top(),
                    band.bottom() + ORIGINAL_PRE_PADDING_Y,
                ),
                ("draft size", format.font_id.size, ORIGINAL_TEXT_XS_SIZE),
                (
                    "draft line height",
                    draft.height(),
                    ORIGINAL_TEXT_XS_LINE_HEIGHT * rows as f32,
                ),
            ]);
            if format.font_id.family != egui::FontFamily::Monospace
                || format.color != tokens.foreground
            {
                failures.push(format!(
                    "draft font-mono text-app-foreground: {:?} {:?}",
                    format.font_id, format.color
                ));
            }
        }
        None => failures.push("no draft text".into()),
    }
    failures.extend(
        measures
            .into_iter()
            .filter(|(_, actual, expected)| (actual - expected).abs() > TOLERANCE)
            .map(|(what, actual, expected)| format!("{what} {actual} instead of {expected}")),
    );
    assert!(failures.is_empty(), "band {band:?}: {failures:#?}");
}
