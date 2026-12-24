use eframe::egui;
use taide_model::ids::ProjectId;
use taide_native_editor::document::DocumentId;
use taide_native_editor::view::{Selection, SelectionSet, ViewId};

use crate::application::NativeApplication;
use crate::application::code_lenses_tests::click;
use crate::application::inlay_hints_tests::{
    Fixture, body_view, fixture_in_package, fixture_with_language, key, paint, wait,
};

const SYMBOL: &str = "method";
const TYPED: &str = "draft ";
const FRAMES_AFTER_EDIT: usize = 4;

/// The fixture swaps the language server bridge after its first frames, which leaves the request
/// those frames sent without an answer, so the symbols start over with the mock's session.
fn fixture() -> Fixture {
    let mut fixture = fixture_in_package("--native-symbols", |application, project, document| {
        !application
            .editor_state
            .lsp
            .as_ref()
            .unwrap()
            .symbol_providers(project, document)
            .is_empty()
    });
    let application = fixture.application.as_mut().unwrap();
    application.editor_state.editor_symbols = crate::editor_symbols::State::default();
    let document = application.files[&fixture.path].id;
    wait(application, &fixture.context, "symbols", |application| {
        has_symbols(application, &fixture.project, document)
    });
    fixture
}

fn has_symbols(application: &NativeApplication, project: &ProjectId, document: DocumentId) -> bool {
    let snapshot = application.store.documents().snapshot(document).unwrap();
    let index = application
        .editor_state
        .editor_symbols
        .palette(Some(project), Some(&snapshot));
    !index.is_pending && index.entries.is_some_and(|entries| entries.len() == 2)
}

fn symbol_labels(output: &egui::FullOutput, body_left: f32) -> [Vec<egui::Pos2>; 2] {
    let labels = output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == SYMBOL => {
                Some(text.pos + text.galley.size() / 2.0)
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    let (outline, breadcrumb) = labels
        .into_iter()
        .partition::<Vec<_>, _>(|position| position.x < body_left);
    [outline, breadcrumb]
}

fn place(application: &mut NativeApplication, context: &egui::Context, view: ViewId, head: usize) {
    application
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection { anchor: head, head }],
            },
            Default::default(),
            Vec::new(),
        )
        .unwrap();
    paint(application, context, Vec::new());
    let id = application
        .editor_state
        .editor_keymap_targets
        .iter()
        .find_map(|((viewport, id), (target, _))| {
            (*viewport == context.viewport_id() && *target == view).then_some(*id)
        })
        .unwrap();
    context.memory_mut(|memory| memory.request_focus(id));
}

fn open_outline(fixture: &mut Fixture) -> f32 {
    let application = fixture.application.as_mut().unwrap();
    let slot = application
        .services
        .state
        .session
        .read()
        .focused_shell_slot
        .clone()
        .unwrap();
    application
        .explorer_search_state
        .symbol_sidebars
        .entry(&fixture.project, &slot)
        .view = crate::symbol_sidebar::View::Outline;
    paint(application, &fixture.context, Vec::new());
    paint(application, &fixture.context, Vec::new());
    let view = body_view(application, &fixture.path, &fixture.tab);
    application
        .editor_state
        .surface
        .links
        .geometry(view)
        .unwrap()
        .rect
        .left()
}

#[test]
fn 실제_app은_본문을_고치는_동안_원본처럼_아웃라인과_경로_줄의_심볼을_그대로_보인다() {
    let mut fixture = fixture();
    let body_left = open_outline(&mut fixture);
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let document = application.files[&fixture.path].id;
    let view = body_view(application, &fixture.path, &fixture.tab);
    let text = |application: &NativeApplication| {
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string()
    };
    let inside = text(application).find(SYMBOL).unwrap() + 2;
    place(application, context, view, inside);
    let shown = symbol_labels(&paint(application, context, Vec::new()), body_left);
    assert_eq!(shown.each_ref().map(Vec::len), [1, 1]);
    for typed in ["x", "y", "z"] {
        let mut output = paint(application, context, vec![egui::Event::Text(typed.into())]);
        for frame in 0..FRAMES_AFTER_EDIT {
            let shown = symbol_labels(&output, body_left);
            assert_eq!(
                shown.each_ref().map(Vec::len),
                [1, 1],
                "after {typed}, frame {frame}"
            );
            eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
            output = paint(application, context, Vec::new());
        }
    }
    assert!(text(application).contains("mexyzthod"));
    wait(application, context, "symbols refreshed", |application| {
        has_symbols(application, &fixture.project, document)
    });
    let shown = symbol_labels(&paint(application, context, Vec::new()), body_left);
    assert_eq!(shown[0].len(), 1);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_app에서_고친_직후_누른_아웃라인은_편집만큼_옮겨진_심볼로_간다() {
    let mut fixture = fixture();
    let body_left = open_outline(&mut fixture);
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let document = application.files[&fixture.path].id;
    let view = body_view(application, &fixture.path, &fixture.tab);
    place(application, context, view, 0);
    paint(application, context, vec![egui::Event::Text(TYPED.into())]);
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    let [outline, _] = symbol_labels(&paint(application, context, Vec::new()), body_left);
    click(application, context, outline[0]);
    let target = application
        .store
        .documents()
        .snapshot(document)
        .unwrap()
        .rope
        .to_string()
        .find(SYMBOL)
        .unwrap();
    for _ in 0..FRAMES_AFTER_EDIT {
        eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
        paint(application, context, Vec::new());
    }
    let selection = &application.store.views().get(view).unwrap().selection;
    assert_eq!(selection.selections[selection.primary].head, target);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

const PACKAGE: &str = "{\n  \"name\": \"sample\",\n  \"scripts\": {\n    \"build\": \"b\",\n    \"test\": \"t\"\n  },\n  \"dependencies\": {\n    \"react\": \"1\",\n    \"zod\": \"2\"\n  }\n}\n";
const PACKAGE_KEYS: [&str; 7] = [
    "name",
    "scripts",
    "build",
    "test",
    "dependencies",
    "react",
    "zod",
];
const ROW_LEFT_TO_CHEVRON: f32 = 32.0;

fn outline_rows(output: &egui::FullOutput, body_left: f32) -> Vec<(String, egui::Pos2)> {
    let mut rows = output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text)
                if text.pos.x < body_left && PACKAGE_KEYS.contains(&text.galley.text()) =>
            {
                Some((
                    text.galley.text().to_owned(),
                    text.pos + egui::vec2(0.0, text.galley.size().y / 2.0),
                ))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    rows.sort_by(|left, right| left.1.y.total_cmp(&right.1.y));
    rows
}

#[test]
fn 실제_app의_json_아웃라인은_자식을_자기_부모_아래에_두고_접기와_화살표가_그_순서를_따른다() {
    let mut fixture = fixture_with_language(PACKAGE, "json");
    let body_left = open_outline(&mut fixture);
    let application = fixture.application.as_mut().unwrap();
    let context = &fixture.context;
    let document = application.files[&fixture.path].id;
    let view = body_view(application, &fixture.path, &fixture.tab);
    wait(application, context, "json symbols", |application| {
        let snapshot = application.store.documents().snapshot(document).unwrap();
        application
            .editor_state
            .editor_symbols
            .palette(Some(&fixture.project), Some(&snapshot))
            .entries
            .is_some_and(|entries| entries.len() == PACKAGE_KEYS.len())
    });
    let shown = |output: &egui::FullOutput| {
        outline_rows(output, body_left)
            .into_iter()
            .map(|(name, _)| name)
            .collect::<Vec<_>>()
    };
    let output = paint(application, context, Vec::new());
    assert_eq!(shown(&output), PACKAGE_KEYS);

    let rows = outline_rows(&output, body_left);
    let scripts = rows[1].1;
    click(
        application,
        context,
        scripts - egui::vec2(ROW_LEFT_TO_CHEVRON, 0.0),
    );
    let output = paint(application, context, Vec::new());
    assert_eq!(
        shown(&output),
        ["name", "scripts", "dependencies", "react", "zod"]
    );

    for pressed in [
        egui::Key::ArrowDown,
        egui::Key::ArrowDown,
        egui::Key::ArrowRight,
        egui::Key::ArrowRight,
        egui::Key::ArrowDown,
        egui::Key::ArrowDown,
        egui::Key::ArrowRight,
        egui::Key::Enter,
    ] {
        paint(application, context, key(pressed, egui::Modifiers::NONE));
    }
    let output = paint(application, context, Vec::new());
    assert_eq!(shown(&output), PACKAGE_KEYS);
    let selection = &application.store.views().get(view).unwrap().selection;
    let head = selection.selections[selection.primary].head;
    assert!(
        PACKAGE[head..].trim_start_matches('"').starts_with("react"),
        "{:?}",
        &PACKAGE[head..]
    );
}
