use std::collections::HashMap;
use std::path::PathBuf;

use eframe::egui;
use taide_model::ids::TabId;
use taide_model::layout::{PaneNode, Tab, TabKind};
use taide_native_ui::commands::ShellMutation;
use taide_native_ui::ui_tokens::Tokens;

use crate::application::inlay_hints_tests::{fixture_with_view_state_and_setup, paint, wait};

const TEXT: &str = "class\n  body\nend";
const DRAFT_LINES: usize = 200;
const ORIGINAL_SCROLLBAR_SIZE: f32 = 10.0;
const ORIGINAL_SCROLLBAR_THUMB_RADIUS: u8 = 5;
const WINDOW_RIGHT: f32 = 1000.0;
const TOLERANCE: f32 = 0.5;

fn long_draft() -> String {
    (0..DRAFT_LINES)
        .map(|line| format!("draft line {line}"))
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn 실제_원본이_지워진_초안_보기가_넘치면_원본_pre_overflow_auto처럼_오른쪽_끝_10px_둥근_막대를_그린다()
 {
    let draft = long_draft();
    let tab = TabId::new();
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
        .submit(ShellMutation::ActivateTab(tab))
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
    let output = paint(application, &context, Vec::new());
    let thumb_color = Tokens::resolve(&context).scrollbar_thumb;
    let text = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == draft => {
                Some(text.galley.rect.translate(text.pos.to_vec2()))
            }
            _ => None,
        })
        .expect("the draft text");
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
            && (thumb.rect.top() - text.top()).abs() < TOLERANCE,
        "the flex-1 pre puts its 10px bar on the right edge of the editor area, starting at the \
         top of the draft: {thumb:?} {text:?}"
    );
    assert!(
        text.right() <= thumb.rect.left() + TOLERANCE,
        "the draft lays out left of the bar: {text:?} {thumb:?}"
    );
    assert_eq!(
        thumb.corner_radius,
        egui::CornerRadius::same(ORIGINAL_SCROLLBAR_THUMB_RADIUS)
    );
}
