use super::*;
use crate::application::inlay_hints_tests::{
    body_view, fixture_with_language, fixture_with_lossy_css, fixture_with_view_state, key, paint,
    text_contains, wait,
};
use taide_native_editor::symbol_locations::{Command, Kind, Mode};
use taide_native_editor::view::{Selection, SelectionSet};
use taide_native_ui::editor_message::READ_ONLY_EDITOR;

const CSS: &str = ".a { margin: 0; }\n.b { padding: 0; }\n";
const LOSSY_CSS: &[u8] = b".a { margin: 0; }\n.b { padding: 0; }\n/* \xff */\n";
const MARGIN: &str = "margin";
const WORD_OFFSET: usize = 2;
const FADE_FRAMES: usize = 12;
const RUST: &str = "fn main() {\n    helper();\n}\n";
const HELPER: &str = "helper";
const SCSS: &str = "$gap: 1; .a { margin: $gap; }\n";
const SCSS_VARIABLE: &str = "$gap";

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
    application.editor_state.document_edits.push((
        tab.clone(),
        DocumentEdit::Location(Command::Request { kind, mode }),
    ));
}

#[test]
fn 실제_app의_읽기전용_문서에_입력하면_커서에_원본_문구_말풍선을_띄우고_이동과_escape에_닫는다() {
    let mut fixture = fixture_with_lossy_css(CSS, LOSSY_CSS);
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    let disk = String::from_utf8_lossy(LOSSY_CSS).into_owned();
    assert!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .metadata
            .read_only
    );
    assert_eq!(text(application, view), disk);
    let caret = CSS.find(MARGIN).unwrap();
    place_cursor(application, view, caret);
    focus_body(application, &context, view);
    assert_eq!(
        application.editor_state.surface.message.visible_text(view),
        None
    );

    paint(application, &context, vec![egui::Event::Text("x".into())]);
    assert_eq!(text(application, view), disk);
    assert_eq!(
        application.editor_state.surface.message.visible_text(view),
        Some(READ_ONLY_EDITOR)
    );
    let output = settle(application, &context);
    assert!(text_contains(&output, READ_ONLY_EDITOR));
    let painted = application
        .editor_state
        .surface
        .message
        .painted(view)
        .unwrap();
    assert_eq!(painted.opacity, 1.0);
    assert!(!logged(application, "ReadOnly"));

    paint(
        application,
        &context,
        key(egui::Key::ArrowRight, egui::Modifiers::NONE),
    );
    assert_eq!(
        application.editor_state.surface.message.visible_text(view),
        None
    );
    let output = settle(application, &context);
    assert!(!text_contains(&output, READ_ONLY_EDITOR));
    assert_eq!(application.editor_state.surface.message.painted(view), None);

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
        application.editor_state.surface.message.visible_text(view),
        Some(READ_ONLY_EDITOR)
    );
    paint(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    assert_eq!(
        application.editor_state.surface.message.visible_text(view),
        None
    );
    assert_eq!(
        application.store.views().get(view).unwrap().selection,
        selected
    );
    assert_eq!(text(application, view), disk);
    assert!(!logged(application, "ReadOnly"));
}

#[test]
fn 실제_app의_말풍선을_눌러도_본문의_커서와_초점과_말풍선이_그대로다() {
    let mut fixture = fixture_with_lossy_css(CSS, LOSSY_CSS);
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let caret = CSS.find("padding").unwrap();
    place_cursor(application, view, caret);
    focus_body(application, &context, view);
    paint(application, &context, vec![egui::Event::Text("x".into())]);
    settle(application, &context);
    let before = application
        .store
        .views()
        .get(view)
        .unwrap()
        .selection
        .clone();
    let body = context.memory(|memory| memory.focused());
    let position = application
        .editor_state
        .surface
        .message
        .painted(view)
        .unwrap()
        .message
        .center();
    paint(
        application,
        &context,
        vec![egui::Event::PointerMoved(position)],
    );
    for pressed in [true, false] {
        paint(
            application,
            &context,
            vec![egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: egui::Modifiers::NONE,
            }],
        );
    }
    settle(application, &context);
    assert_eq!(
        application.store.views().get(view).unwrap().selection,
        before
    );
    assert_eq!(context.memory(|memory| memory.focused()), body);
    assert_eq!(
        application.editor_state.surface.message.visible_text(view),
        Some(READ_ONLY_EDITOR)
    );
}

#[test]
fn 실제_app의_말풍선이_덮은_색_견본은_눌러도_선택기를_열지_않는다() {
    const LINE: &str = ".a { color: #ff0000; color: #ff0000; color: #ff0000; }\n";
    const LINE_COUNT: usize = 6;
    const CARET_LINE: usize = 3;
    let text = LINE.repeat(LINE_COUNT);
    let lossy = [text.as_bytes(), b"/* \xff */\n"].concat();
    let mut fixture = fixture_with_lossy_css(&text, &lossy);
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let swatches = |application: &NativeApplication| {
        let geometry = application.editor_state.surface.links.geometry(view);
        geometry
            .map(|geometry| geometry.color_swatches())
            .unwrap_or_default()
    };
    wait(application, &context, "색 견본", |application| {
        !swatches(application).is_empty()
    });
    let caret = LINE.len() * CARET_LINE + LINE.find("color").unwrap();
    place_cursor(application, view, caret);
    focus_body(application, &context, view);
    paint(application, &context, vec![egui::Event::Text("x".into())]);
    settle(application, &context);
    let bubble = application
        .editor_state
        .surface
        .message
        .painted(view)
        .unwrap()
        .message;
    let covered = swatches(application)
        .into_iter()
        .map(|(_, _, swatch)| swatch.center())
        .filter(|swatch| bubble.contains(*swatch))
        .collect::<Vec<_>>();
    assert!(!covered.is_empty(), "{bubble:?}");
    for swatch in covered {
        paint(
            application,
            &context,
            vec![egui::Event::PointerMoved(swatch)],
        );
        for pressed in [true, false] {
            paint(
                application,
                &context,
                vec![egui::Event::PointerButton {
                    pos: swatch,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                }],
            );
            assert!(!application.editor_state.surface.colors.is_visible(view));
        }
        settle(application, &context);
        assert_eq!(
            application.editor_state.surface.message.visible_text(view),
            Some(READ_ONLY_EDITOR)
        );
    }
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
        application.editor_state.surface.message.visible_text(view) == Some(named.as_str())
    });
    let output = settle(application, &context);
    assert!(text_contains(&output, &named));
    assert!(
        application
            .editor_state
            .editor_locations
            .current(view)
            .is_none()
    );
    assert!(!logged(application, "symbol location not found"));

    let unnamed = Kind::Definition.no_result_message(None);
    place_cursor(application, view, CSS.find('{').unwrap() + 1);
    paint(application, &context, Vec::new());
    assert_eq!(
        application.editor_state.surface.message.visible_text(view),
        None
    );
    request(application, &tab, Kind::Definition, Mode::Peek);
    wait(
        application,
        &context,
        "peek definition message",
        |application| {
            application.editor_state.surface.message.visible_text(view) == Some(unnamed.as_str())
        },
    );
    assert!(
        application
            .editor_state
            .editor_locations
            .current(view)
            .is_none()
    );
    assert!(!logged(application, "symbol location not found"));
}

#[test]
fn 실제_app의_lsp_정의_요청이_서버_오류로_끝나도_원본처럼_단어를_넣은_결과없음_말풍선을_띄운다() {
    let mut fixture = fixture_with_view_state(
        "--native-locations-error",
        false,
        |application, project, document| {
            let snapshot = application.store.documents().snapshot(document).unwrap();
            application.editor_state.lsp.as_ref().is_some_and(|lsp| {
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
        |application| {
            application.editor_state.surface.message.visible_text(view) == Some(named.as_str())
        },
    );
    assert!(
        application
            .editor_state
            .editor_locations
            .current(view)
            .is_none()
    );
    assert!(!logged(application, "symbol locations failed"));
}

/// Opens a references peek on the SCSS variable and begins Go to Definition from its preview
/// editor; answers the preview view and that request.
fn preview_definition_request(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
    tab: &TabId,
) -> (ViewId, crate::editor_locations::Request) {
    place_cursor(application, view, SCSS.rfind(SCSS_VARIABLE).unwrap() + 1);
    focus_body(application, context, view);
    request(application, tab, Kind::References, Mode::Peek);
    wait(application, context, "peek preview", |application| {
        application
            .editor_state
            .editor_locations
            .current(view)
            .and_then(|session| session.preview)
            .is_some_and(|preview| crate::editor_context_menu::body(context, preview).is_some())
    });
    let session = application
        .editor_state
        .editor_locations
        .current(view)
        .unwrap();
    let (preview, project) = (session.preview.unwrap(), session.request.project.clone());
    let located = application
        .editor_state
        .editor_locations
        .begin(
            project,
            &application.store,
            preview,
            crate::editor_locations::Lookup {
                kind: Kind::Definition,
                mode: Mode::GoTo,
            },
            std::collections::HashSet::new(),
            None,
        )
        .unwrap();
    assert_eq!(located.owner, view);
    (preview, located)
}

#[test]
fn 실제_app의_peek_내장_편집기_요청이_결과없이_끝나면_그_내장_편집기에_말풍선을_띄우고_peek를_남기며_기록하지_않는다()
 {
    let mut fixture = fixture_with_language(SCSS, "scss");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let tab = fixture.tab.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &tab);
    let (preview, located) = preview_definition_request(application, &context, view, &tab);

    application.consume_location_model(
        located,
        Arc::new(taide_native_editor::symbol_locations::Locations::new(
            Vec::new(),
        )),
    );
    let unnamed = Kind::Definition.no_result_message(None);
    let shown = application
        .editor_state
        .editor_locations
        .messages
        .visible_text(preview)
        .expect("preview message")
        .to_owned();
    assert!(shown.starts_with(&unnamed), "{shown}");
    assert_eq!(
        application.editor_state.surface.message.visible_text(view),
        None
    );
    let output = settle(application, &context);
    assert!(text_contains(&output, &shown));
    assert!(
        application
            .editor_state
            .editor_locations
            .current(view)
            .is_some_and(|session| session.shown && session.preview == Some(preview)),
        "바깥 peek는 그대로 남습니다"
    );
    assert!(!logged(application, "symbol location not found"));
}

#[test]
fn 실제_app의_peek가_닫힌_뒤_도착한_내장_편집기_요청의_응답은_받지_않아_말풍선도_기록도_남기지_않는다()
 {
    let mut fixture = fixture_with_language(SCSS, "scss");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let tab = fixture.tab.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &tab);
    let (preview, located) = preview_definition_request(application, &context, view, &tab);

    application.editor_state.editor_locations.close(view);
    wait(application, &context, "preview detached", |application| {
        application.store.views().get(preview).is_none()
    });
    let accepted = application.editor_state.editor_locations.accept(
        &located,
        &application.store,
        std::collections::HashSet::new(),
        Ok(crate::editor_locations::Response { groups: Vec::new() }),
    );
    assert!(
        matches!(accepted, Ok(None)),
        "닫힌 peek의 미리보기 요청은 현재 요청이 아닙니다"
    );
    assert_eq!(
        application
            .editor_state
            .editor_locations
            .messages
            .visible_text(preview),
        None
    );
    assert!(!logged(application, "symbol location message failed"));
}
