use super::*;
use crate::application::inlay_hints_tests::{
    Fixture, body_view, fixture_with_view_state, paint, text_contains, wait,
};
use crate::application::selection_ranges_tests::run_palette;
use taide_native_editor::semantic_tokens::Target;
use taide_native_editor::view::{Selection, SelectionSet};

const TEXT: &str = "fn main() {\n    let value = 1; // value\n}";
const TOKEN_COUNT: usize = 3;
const VALUE: &str = "value";
const CHANGED_VARIABLE: &str = "#123456";
const CHANGED_VARIABLE_COLOR: [u8; 4] = [0x12, 0x34, 0x56, u8::MAX];
const CROSS_FILE_PEEK_TEXT: &str = "fn peek() {}\n    // value\n";
const CROSS_FILE_TOKEN_COUNT: usize = 1;
const BODY_AND_CROSS_FILE_PEEK_VALUES: usize = 3;

fn fixture() -> Fixture {
    fixture_with_mode("--native-semantic-tokens")
}

fn fixture_with_mode(mode: &str) -> Fixture {
    fixture_with_view_state(
        mode,
        false,
        |application, project, document| {
            !application
                .editor_state
                .lsp
                .as_ref()
                .unwrap()
                .ready_semantic_token_providers(
                    project,
                    &application.store.documents().snapshot(document).unwrap(),
                )
                .is_empty()
        },
        None,
        TEXT,
    )
}

fn color(application: &NativeApplication, target: Target) -> egui::Color32 {
    let [red, green, blue, alpha] = application
        .editor_state
        .editor_syntax
        .semantic_styles()
        .unwrap()
        .1[target.index()]
    .foreground;
    egui::Color32::from_rgba_unmultiplied(red, green, blue, alpha)
}

fn sections(output: &egui::FullOutput, label: &str, color: egui::Color32) -> usize {
    output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) => Some(text),
            _ => None,
        })
        .flat_map(|text| {
            text.galley.job.sections.iter().filter(|section| {
                &text.galley.job.text[section.byte_range.start.0..section.byte_range.end.0] == label
                    && section.format.color == color
            })
        })
        .count()
}

fn has_layer(application: &NativeApplication, document: DocumentId) -> bool {
    application
        .editor_state
        .surface
        .semantic
        .layer(document)
        .is_some_and(|layer| layer.tokens().len() == TOKEN_COUNT)
}

#[test]
fn 실제_app_semantic_응답은_본문_글자색을_바꾸고_입력을_따라가며_설정을_끄면_textmate로_돌아간다() {
    let mut fixture = fixture();
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let document = application.files[&path].id;
    let view = body_view(application, &path, &fixture.tab);
    wait(application, &context, "semantic layer", |application| {
        has_layer(application, document)
    });
    let variable = color(application, Target::Variable);
    let shown = paint(application, &context, Vec::new());
    assert_eq!(sections(&shown, VALUE, variable), 2);
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    application
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection { anchor: 0, head: 0 }],
            },
            Default::default(),
            Vec::new(),
        )
        .unwrap();
    let typed = paint(application, &context, vec![egui::Event::Text("z".into())]);
    assert!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string()
            .starts_with("zfn")
    );
    assert!(text_contains(&typed, "zfn"));
    assert_eq!(sections(&typed, VALUE, variable), 2);
    application
        .services
        .state
        .settings
        .write()
        .editor_semantic_highlighting = false;
    let disabled = paint(application, &context, Vec::new());
    assert!(
        application
            .editor_state
            .surface
            .semantic
            .layer(document)
            .is_none()
    );
    assert!(
        !application
            .editor_state
            .surface
            .semantic
            .is_requesting(document)
    );
    assert!(sections(&disabled, VALUE, variable) < 2);
    application
        .services
        .state
        .settings
        .write()
        .editor_semantic_highlighting = true;
    wait(
        application,
        &context,
        "semantic layer again",
        |application| has_layer(application, document),
    );
    let shown = paint(application, &context, Vec::new());
    assert_eq!(sections(&shown, VALUE, variable), 2);
}

#[test]
fn 실제_app_peek_미리보기는_같은_문서의_semantic_색을_본문과_함께_쓴다() {
    let mut fixture = fixture();
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let document = application.files[&path].id;
    let view = body_view(application, &path, &fixture.tab);
    wait(application, &context, "semantic layer", |application| {
        has_layer(application, document)
    });
    let variable = color(application, Target::Variable);
    let caret = TEXT.find(VALUE).unwrap() + 1;
    application
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: caret,
                    head: caret,
                }],
            },
            Default::default(),
            Vec::new(),
        )
        .unwrap();
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    run_palette(application, &context, "monaco.editor.action.peekDefinition");
    wait(application, &context, "peek preview", |application| {
        application
            .editor_state
            .editor_locations
            .current(view)
            .is_some_and(|session| session.preview.is_some())
    });
    let preview = application
        .editor_state
        .editor_locations
        .current(view)
        .unwrap()
        .preview
        .unwrap();
    assert_eq!(
        application.store.views().get(preview).unwrap().document,
        document
    );
    let shown = paint(application, &context, Vec::new());
    assert_eq!(sections(&shown, VALUE, variable), 4);
}

#[test]
fn 실제_app_다른_파일_peek_미리보기도_그_파일의_semantic_색을_본문과_같은_규칙으로_쓴다() {
    let mut fixture = fixture_with_mode("--native-semantic-tokens-cross-file");
    std::fs::write(&fixture.peek_path, CROSS_FILE_PEEK_TEXT).unwrap();
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let document = application.files[&path].id;
    let view = body_view(application, &path, &fixture.tab);
    wait(application, &context, "semantic layer", |application| {
        has_layer(application, document)
    });
    let variable = color(application, Target::Variable);
    let caret = TEXT.find(VALUE).unwrap() + 1;
    application
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: caret,
                    head: caret,
                }],
            },
            Default::default(),
            Vec::new(),
        )
        .unwrap();
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    run_palette(application, &context, "monaco.editor.action.peekDefinition");
    wait(
        application,
        &context,
        "cross-file peek layer",
        |application| {
            application
                .editor_state
                .editor_locations
                .current(view)
                .and_then(|session| session.preview)
                .and_then(|preview| application.store.views().get(preview))
                .is_some_and(|preview| {
                    preview.document != document
                        && application
                            .editor_state
                            .surface
                            .semantic
                            .layer(preview.document)
                            .is_some_and(|layer| layer.tokens().len() == CROSS_FILE_TOKEN_COUNT)
                })
        },
    );
    let shown = paint(application, &context, Vec::new());
    assert_eq!(
        sections(&shown, VALUE, variable),
        BODY_AND_CROSS_FILE_PEEK_VALUES
    );
    eframe::App::on_exit(application);
    assert!(
        !application
            .editor_state
            .surface
            .semantic
            .is_requesting(document)
    );
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_app_테마가_바뀌면_semantic_색을_지운_뒤_새_테마_색으로_다시_요청한다() {
    let mut fixture = fixture();
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let document = application.files[&path].id;
    wait(application, &context, "semantic layer", |application| {
        has_layer(application, document)
    });
    let generation = application
        .editor_state
        .editor_syntax
        .semantic_styles()
        .unwrap()
        .0;
    let mut theme = application.settings_state.resolved_theme.clone();
    theme
        .syntax
        .get_mut("variable")
        .expect("bundled theme has a variable style")
        .fg = CHANGED_VARIABLE.into();
    application.settings_state.resolved_theme = theme;
    wait(application, &context, "theme styles", |application| {
        application
            .editor_state
            .editor_syntax
            .semantic_styles()
            .is_some_and(|(changed, _)| changed != generation)
    });
    assert!(
        application
            .editor_state
            .surface
            .semantic
            .layer(document)
            .is_none()
    );
    wait(
        application,
        &context,
        "semantic layer after theme",
        |application| has_layer(application, document),
    );
    let variable = color(application, Target::Variable);
    assert_eq!(variable.to_array(), CHANGED_VARIABLE_COLOR);
    let shown = paint(application, &context, Vec::new());
    assert_eq!(sections(&shown, VALUE, variable), 2);
}
