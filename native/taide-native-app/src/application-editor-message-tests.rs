use std::path::Path;

use super::*;
use crate::application::inlay_hints_tests::{
    body_view, fixture_with_language, fixture_with_view_state, key, paint, text_contains, wait,
};
use taide_native_editor::symbol_locations::{Command, Kind, Mode};
use taide_native_editor::view::{Selection, SelectionSet};
use taide_native_ui::editor_message::READ_ONLY_EDITOR;

const CSS: &str = ".a { margin: 0; }\n.b { padding: 0; }\n";
const MARGIN: &str = "margin";
const WORD_OFFSET: usize = 2;
const FADE_FRAMES: usize = 12;
const RUST: &str = "fn main() {\n    helper();\n}\n";
const HELPER: &str = "helper";

fn place_cursor(application: &mut NativeApplication, view: ViewId, byte: usize) {
    let current = application.store.views().get(view).unwrap().clone();
    application
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: byte,
                    head: byte,
                }],
            },
            current.scroll,
            current.folds,
        )
        .unwrap();
}

fn focus_body(application: &mut NativeApplication, context: &egui::Context, view: ViewId) {
    paint(application, context, Vec::new());
    let body = crate::editor_context_menu::body(context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    paint(application, context, Vec::new());
}

fn settle(application: &mut NativeApplication, context: &egui::Context) -> egui::FullOutput {
    let mut output = paint(application, context, Vec::new());
    for _ in 0..FADE_FRAMES {
        output = paint(application, context, Vec::new());
    }
    output
}

fn text(application: &NativeApplication, view: ViewId) -> String {
    let document = application.store.views().get(view).unwrap().document;
    application
        .store
        .documents()
        .snapshot(document)
        .unwrap()
        .rope
        .to_string()
}

fn logged(application: &NativeApplication, fragment: &str) -> bool {
    application
        .failure_log
        .logged
        .iter()
        .any(|message| message.contains(fragment))
}

fn request(application: &mut NativeApplication, tab: &TabId, kind: Kind, mode: Mode) {
    application.document_edits.push((
        tab.clone(),
        DocumentEdit::Location(Command::Request { kind, mode }),
    ));
}

#[test]
fn 실제_app의_읽기전용_문서에_입력하면_커서에_원본_문구_말풍선을_띄우고_이동과_escape에_닫는다() {
    let mut fixture = fixture_with_language(CSS, "css");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    let mut file = taide_file::service::open_file(Path::new(&path), &[], false).unwrap();
    file.read_only = true;
    application
        .store
        .observe_file(document, Path::new(&path), file)
        .unwrap();
    let caret = CSS.find(MARGIN).unwrap();
    place_cursor(application, view, caret);
    focus_body(application, &context, view);
    assert_eq!(application.editor_state.message.visible_text(view), None);

    paint(application, &context, vec![egui::Event::Text("x".into())]);
    assert_eq!(text(application, view), CSS);
    assert_eq!(
        application.editor_state.message.visible_text(view),
        Some(READ_ONLY_EDITOR)
    );
    let output = settle(application, &context);
    assert!(text_contains(&output, READ_ONLY_EDITOR));
    let painted = application.editor_state.message.painted(view).unwrap();
    assert_eq!(painted.opacity, 1.0);
    assert!(!logged(application, "ReadOnly"));

    paint(
        application,
        &context,
        key(egui::Key::ArrowRight, egui::Modifiers::NONE),
    );
    assert_eq!(application.editor_state.message.visible_text(view), None);
    let output = settle(application, &context);
    assert!(!text_contains(&output, READ_ONLY_EDITOR));
    assert_eq!(application.editor_state.message.painted(view), None);

    let current = application.store.views().get(view).unwrap().clone();
    let selected = SelectionSet {
        primary: 0,
        selections: vec![Selection {
            anchor: caret,
            head: caret + MARGIN.len(),
        }],
    };
    application
        .store
        .set_view_state(view, selected.clone(), current.scroll, current.folds)
        .unwrap();
    paint(
        application,
        &context,
        key(egui::Key::Backspace, egui::Modifiers::NONE),
    );
    assert_eq!(
        application.editor_state.message.visible_text(view),
        Some(READ_ONLY_EDITOR)
    );
    paint(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    assert_eq!(application.editor_state.message.visible_text(view), None);
    assert_eq!(
        application.store.views().get(view).unwrap().selection,
        selected
    );
    assert_eq!(text(application, view), CSS);
    assert!(!logged(application, "ReadOnly"));
}

#[test]
fn 실제_app의_결과없는_정의_이동과_peek는_단어를_넣은_말풍선을_띄우고_기록하지_않는다() {
    let mut fixture = fixture_with_language(CSS, "css");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let tab = fixture.tab.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &tab);
    let named = Kind::Definition.no_result_message(Some(MARGIN));
    place_cursor(application, view, CSS.find(MARGIN).unwrap() + WORD_OFFSET);
    focus_body(application, &context, view);

    request(application, &tab, Kind::Definition, Mode::GoTo);
    wait(application, &context, "definition message", |application| {
        application.editor_state.message.visible_text(view) == Some(named.as_str())
    });
    let output = settle(application, &context);
    assert!(text_contains(&output, &named));
    assert!(application.editor_locations.current(view).is_none());
    assert!(!logged(application, "symbol location not found"));

    let unnamed = Kind::Definition.no_result_message(None);
    place_cursor(application, view, CSS.find('{').unwrap() + 1);
    paint(application, &context, Vec::new());
    assert_eq!(application.editor_state.message.visible_text(view), None);
    request(application, &tab, Kind::Definition, Mode::Peek);
    wait(
        application,
        &context,
        "peek definition message",
        |application| application.editor_state.message.visible_text(view) == Some(unnamed.as_str()),
    );
    assert!(application.editor_locations.current(view).is_none());
    assert!(!logged(application, "symbol location not found"));
}

#[test]
fn 실제_app의_lsp_정의_요청이_서버_오류로_끝나도_원본처럼_단어를_넣은_결과없음_말풍선을_띄운다() {
    let mut fixture = fixture_with_view_state(
        "--native-locations-error",
        false,
        |application, project, document| {
            let snapshot = application.store.documents().snapshot(document).unwrap();
            application.lsp.as_ref().is_some_and(|lsp| {
                !lsp.location_providers(project, &snapshot, Kind::Definition)
                    .is_empty()
            })
        },
        None,
        RUST,
    );
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let tab = fixture.tab.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &tab);
    let named = Kind::Definition.no_result_message(Some(HELPER));
    place_cursor(application, view, RUST.find(HELPER).unwrap() + WORD_OFFSET);
    focus_body(application, &context, view);

    request(application, &tab, Kind::Definition, Mode::GoTo);
    wait(
        application,
        &context,
        "server error definition message",
        |application| application.editor_state.message.visible_text(view) == Some(named.as_str()),
    );
    assert!(application.editor_locations.current(view).is_none());
    assert!(!logged(application, "symbol locations failed"));
}
