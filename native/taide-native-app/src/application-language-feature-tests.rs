use super::editor_drag_drop_tests::{frame, point};
use super::open_and_go_tests::{focus_body, place_caret};
use super::*;
use crate::application::inlay_hints_tests::{
    Fixture, body_view, fixture_with_view_state, key, paint, wait,
};
use crate::application::selection_ranges_tests::run_palette;
use taide_native_editor::documentation::Kind as DocumentationKind;
use taide_native_editor::symbol_locations::{Command, Kind};

const DETACHED_MODE: &str = "--native-locations-detached";
const DETACHED_TEXT: &str = "export const helloWorld = (name: string) => \"hello, world \" + name + \"!\";\nhelloWorld(\"x\");\n";
const NAME: std::ops::Range<usize> = 13..23;
const BODY_START: usize = 26;
const CALL: &str = "helloWorld(\"x\")";
const CALL_NAME: usize = "helloWorld".len();
const COMPLETION_MODE: &str = "--native-completion-contexts";
const COMPLETION_TEXT: &str = "fn alpha() {}\n\n";
const DOCUMENTATION_MODE: &str = "--native-documentation";
const DOCUMENTATION_TEXT: &str = "fn alpha() {}\n\nalpha\n";
const REST_FRAMES: usize = 90;
const COMMAND: egui::Modifiers = egui::Modifiers {
    alt: false,
    ctrl: false,
    shift: false,
    mac_cmd: true,
    command: true,
};
const NO_MODIFIERS: egui::Modifiers = egui::Modifiers::NONE;

fn location_fixture() -> Fixture {
    fixture_with_view_state(
        DETACHED_MODE,
        false,
        |application, project, document| {
            application.editor_state.lsp.as_ref().is_some_and(|lsp| {
                let snapshot = application.store.documents().snapshot(document).unwrap();
                !lsp.location_providers(project, &snapshot, Kind::Definition)
                    .is_empty()
            })
        },
        None,
        DETACHED_TEXT,
    )
}

fn completion_fixture() -> Fixture {
    fixture_with_view_state(
        COMPLETION_MODE,
        false,
        |application, project, document| {
            application.editor_state.lsp.as_ref().is_some_and(|lsp| {
                let snapshot = application.store.documents().snapshot(document).unwrap();
                !lsp.completion_providers(project, &snapshot).is_empty()
            })
        },
        None,
        COMPLETION_TEXT,
    )
}

fn caret(application: &NativeApplication, view: ViewId) -> usize {
    let selection = &application.store.views().get(view).unwrap().selection;
    selection.selections[selection.primary].head
}

fn text(application: &NativeApplication, view: ViewId) -> String {
    let document = application.store.views().get(view).unwrap().document;
    let snapshot = application.store.documents().snapshot(document).unwrap();
    snapshot.rope.to_string()
}

fn labels(application: &NativeApplication, view: ViewId) -> Vec<String> {
    let completion = &application.editor_state.editor_completion;
    if completion.pending(&application.store, view) {
        return Vec::new();
    }
    completion
        .candidates(&application.store, view)
        .unwrap_or_default()
        .into_iter()
        .map(|candidate| candidate.item.label.clone())
        .collect()
}

fn painted(output: &egui::FullOutput) -> Vec<String> {
    output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) => Some(text.galley.job.text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn 실제_app의_정의_계열_이동은_이름과_본문이_떨어진_link에서도_이름으로_이동한다() {
    for action in [
        "revealDefinition",
        "revealDeclaration",
        "goToTypeDefinition",
        "goToImplementation",
    ] {
        let mut fixture = location_fixture();
        let application = fixture.application.as_mut().unwrap();
        let context = &fixture.context;
        let view = body_view(application, &fixture.path, &fixture.tab);
        place_caret(application, view, DETACHED_TEXT.find(CALL).unwrap() + 1);
        focus_body(application, context, view);
        let command = Command::from_action(&format!("editor.action.{action}")).unwrap();
        application
            .editor_state
            .document_edits
            .push((fixture.tab.clone(), DocumentEdit::Location(command)));
        wait(application, context, action, |application| {
            caret(application, view) == NAME.start
        });
        let locations = &application.editor_state.editor_locations;
        assert!(locations.current(view).is_none(), "{action}");
        assert_eq!(
            application.editor_state.surface.message.visible_text(view),
            None,
            "{action}"
        );
    }
}

#[test]
fn 실제_app의_정의_peek은_이름과_본문이_떨어진_link를_보이고_이름을_선택한다() {
    let mut fixture = location_fixture();
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let view = body_view(application, &fixture.path, &fixture.tab);
    place_caret(application, view, DETACHED_TEXT.find(CALL).unwrap() + 1);
    focus_body(application, context, view);
    run_palette(application, context, "monaco.editor.action.peekDefinition");
    let preview = |application: &NativeApplication| {
        application
            .editor_state
            .editor_locations
            .current(view)
            .filter(|session| session.shown && session.preview_selection == Some(0))
            .and_then(|session| session.preview)
    };
    wait(application, context, "definition peek", |application| {
        preview(application).is_some()
    });
    let session = application
        .editor_state
        .editor_locations
        .current(view)
        .unwrap();
    let targets = session.model.as_ref().unwrap().targets().to_vec();
    assert_eq!(targets.len(), 1);
    assert_eq!(targets[0].selection.start.character as usize, NAME.start);
    assert_eq!(targets[0].range.start.character as usize, BODY_START);
    assert_eq!(
        caret(application, preview(application).unwrap()),
        NAME.start
    );
}

#[test]
fn 실제_app의_command_포인터는_떨어진_link의_단어에_밑줄과_본문_미리보기를_보인다() {
    let mut fixture = location_fixture();
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let view = body_view(application, &fixture.path, &fixture.tab);
    focus_body(application, context, view);
    let start = DETACHED_TEXT.find(CALL).unwrap();
    let left = point(application, context, view, start);
    let right = point(application, context, view, start + CALL_NAME);
    let position = point(application, context, view, start + 1);
    let mut moved = vec![egui::Event::PointerMoved(position)];
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
        let output = frame(application, context, std::mem::take(&mut moved), COMMAND);
        let has_underline = output.shapes.iter().any(|shape| {
            matches!(&shape.shape, egui::Shape::LineSegment { points, .. }
                if (points[0].x - left.x).abs() <= 2.0
                    && (points[1].x - right.x).abs() <= 2.0
                    && (points[0].y - left.y).abs() <= 20.0)
        });
        let has_preview = painted(&output)
            .iter()
            .any(|text| text.starts_with("export const helloWorld = (name: string)"));
        if has_underline && has_preview {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "underline={has_underline}; preview={has_preview}; {:?}",
            painted(&output)
        );
        crate::idle_step::idle(context);
    }
}

#[test]
fn 실제_app의_주석_띄어쓰기는_단어_목록을_띄우지_않고_enter로_줄을_바꾼다() {
    let mut fixture = completion_fixture();
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let view = body_view(application, &fixture.path, &fixture.tab);
    let line = COMPLETION_TEXT.len() - 1;
    place_caret(application, view, line);
    focus_body(application, context, view);
    for character in "// hello".chars() {
        paint(
            application,
            context,
            vec![egui::Event::Text(character.to_string())],
        );
    }
    paint(application, context, vec![egui::Event::Text(" ".into())]);
    let completion = &application.editor_state.editor_completion;
    let request = completion.request(&application.store, view).unwrap();
    assert_eq!(request.trigger.as_ref().unwrap().character, " ");
    assert_eq!(request.trigger.as_ref().unwrap().providers.len(), 1);
    wait(application, context, "empty completion", |application| {
        let completion = &application.editor_state.editor_completion;
        completion.request(&application.store, view).is_none()
    });
    paint(application, context, key(egui::Key::Enter, NO_MODIFIERS));
    let text = text(application, view);
    assert!(text[line..].starts_with("// hello \n"), "{text:?}");
}

#[test]
fn 실제_app의_완성_요청은_시작한_방법을_context로_보낸다() {
    let mut fixture = completion_fixture();
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let view = body_view(application, &fixture.path, &fixture.tab);
    place_caret(application, view, COMPLETION_TEXT.len() - 1);
    focus_body(application, context, view);
    let mut expect = |events: Vec<egui::Event>, label: &str| {
        paint(application, context, events);
        wait(application, context, label, |application| {
            labels(application, view) == [label]
        });
    };
    expect(vec![egui::Event::Text("a".into())], "kind 1 none");
    expect(vec![egui::Event::Text("l".into())], "kind 3 none");
    expect(vec![egui::Event::Text(".".into())], "kind 2 .");
    expect(vec![egui::Event::Text("c".into())], "kind 3 none");
    paint(application, context, key(egui::Key::Escape, NO_MODIFIERS));
    assert!(labels(application, view).is_empty());
    paint(
        application,
        context,
        key(egui::Key::Space, egui::Modifiers::CTRL),
    );
    wait(application, context, "manual completion", |application| {
        labels(application, view) == ["kind 1 none"]
    });
}

#[test]
fn 실제_app의_팔레트에서_실행한_제안_호출은_본문에_초점을_돌려주고_목록을_연다() {
    let mut fixture = completion_fixture();
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let view = body_view(application, &fixture.path, &fixture.tab);
    place_caret(application, view, COMPLETION_TEXT.len() - 1);
    focus_body(application, context, view);
    run_palette(application, context, "monaco.editor.action.triggerSuggest");
    wait(application, context, "palette completion", |application| {
        labels(application, view) == ["kind 1 none"]
    });
    let body = crate::editor_context_menu::body(context, view).unwrap();
    assert!(context.memory(|memory| memory.has_focus(body)));
}

fn has_hover(application: &NativeApplication, view: ViewId) -> bool {
    let state = &application.editor_state.editor_documentation;
    state
        .payload(&application.store, view, DocumentationKind::Hover)
        .is_some()
}

#[test]
fn 실제_app의_호버는_입력으로_닫히면_포인터가_움직일_때까지_뜨지_않고_단축키로는_초점을_받는다() {
    let mut fixture = fixture_with_view_state(
        DOCUMENTATION_MODE,
        false,
        |application, project, document| {
            let snapshot = application.store.documents().snapshot(document).unwrap();
            !crate::editor_documentation::providers(
                application.editor_state.lsp.as_ref(),
                project,
                &snapshot,
                DocumentationKind::Hover,
            )
            .is_empty()
        },
        None,
        DOCUMENTATION_TEXT,
    );
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let view = body_view(application, &fixture.path, &fixture.tab);
    let word = DOCUMENTATION_TEXT.rfind("alpha").unwrap();
    place_caret(application, view, word - 1);
    focus_body(application, context, view);
    let position = point(application, context, view, word + 1);
    let hovers = |application: &NativeApplication| has_hover(application, view);
    paint(
        application,
        context,
        vec![egui::Event::PointerMoved(position)],
    );
    wait(application, context, "pointer hover", hovers);
    paint(application, context, vec![egui::Event::Text("x".into())]);
    for _ in 0..REST_FRAMES {
        eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
        paint(application, context, Vec::new());
        assert!(!has_hover(application, view));
    }
    let position = point(application, context, view, word + 3);
    paint(
        application,
        context,
        vec![egui::Event::PointerMoved(position)],
    );
    wait(application, context, "moved hover", hovers);
    let popup = crate::editor_context_menu::body(context, view)
        .unwrap()
        .with("documentation-hover");
    wait(application, context, "painted hover", |_| {
        context.read_response(popup).is_some()
    });
    for chord in [egui::Key::K, egui::Key::I] {
        frame(application, context, key(chord, COMMAND), COMMAND);
        assert!(has_hover(application, view), "{chord:?}");
    }
    wait(application, context, "focused hover", |_| {
        context.memory(|memory| memory.has_focus(popup))
    });
}
