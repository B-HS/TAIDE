use eframe::egui;
use taide_native_editor::view::{Selection, SelectionSet, ViewId};
use taide_native_ui::presentation;

use crate::application::NativeApplication;
use crate::application::inlay_hints_tests::{body_view, fixture_with_language, key, paint, wait};
use crate::application::project_rail_tests::node_rect;

const TEXT: &str = "alpha beta\ngamma delta\n";
const MARKDOWN: &str = "# Title\n\nbody\n";
const MARKDOWN_TOOLBAR_HEIGHT: f32 = 32.0;
const FOLDED: &str = "fn main() {\n    body();\n}\n";
const FOLDED_BODY: std::ops::Range<usize> = 12..23;
const CHEVRON_RIGHT: &str = "\u{eab6}";
const FOLD_ICON_SCALE: f32 = 1.4;
const ABBREVIATION: &str = "a.foo";
const EXPANDED: &str = "<a href=\"\" class=\"foo\"></a>";
const TABSTOP_WIDTH: f32 = 2.0;
const LAYOUT_TOLERANCE: f32 = 0.01;

fn wait_for_layout(application: &mut NativeApplication, context: &egui::Context, view: ViewId) {
    wait(application, context, "editor layout", |application| {
        application
            .editor_state
            .surface
            .links
            .geometry(view)
            .is_some()
    });
}

fn editor_layout(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
) -> (egui::Rect, egui::Rect) {
    let title = presentation::message(&application.locale, "breadcrumbs.title", &[]);
    wait_for_layout(application, context, view);
    let output = paint(application, context, Vec::new());
    let breadcrumbs = node_rect(&output, &title, egui::Rect::EVERYTHING).expect("breadcrumb");
    let geometry = application.editor_state.surface.links.geometry(view);
    (breadcrumbs, geometry.expect("본문").rect)
}

#[test]
fn 실제_app의_본문_첫_줄은_원본처럼_breadcrumb과_마크다운_도구_줄_바로_아래에서_틈_없이_시작한다() {
    for (text, extension, toolbar) in [
        (TEXT, "txt", 0.0),
        (MARKDOWN, "md", MARKDOWN_TOOLBAR_HEIGHT),
    ] {
        let mut fixture = fixture_with_language(text, extension);
        let context = fixture.context.clone();
        context.enable_accesskit();
        let path = fixture.path.clone();
        let application = fixture.application.as_mut().unwrap();
        let view = body_view(application, &path, &fixture.tab);
        let (breadcrumbs, editor) = editor_layout(application, &context, view);
        assert!(
            (editor.top() - breadcrumbs.bottom() - toolbar).abs() < LAYOUT_TOLERANCE,
            "{extension}: {breadcrumbs:?} {editor:?}"
        );
    }
}

#[test]
fn 실제_app의_접힌_줄_단추는_원본_codicon_chevron_right를_글꼴_크기의_1_4배로_그린다() {
    let mut fixture = fixture_with_language(FOLDED, "rs");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    wait_for_layout(application, &context, view);
    let state = application.store.views().get(view).unwrap().clone();
    application
        .store
        .set_view_state(view, state.selection, state.scroll, vec![FOLDED_BODY])
        .unwrap();
    paint(application, &context, Vec::new());
    let output = paint(application, &context, Vec::new());
    let icon = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == CHEVRON_RIGHT => {
                Some(text.galley.job.sections[0].format.font_id.clone())
            }
            _ => None,
        })
        .expect("접힌 줄의 단추");
    assert_eq!(
        icon.family,
        egui::FontFamily::Name(taide_native_ui::font_families::CODICON_FAMILY.into())
    );
    let font_size = application.editor.appearance.font.size;
    assert!((icon.size - font_size * FOLD_ICON_SCALE).abs() < LAYOUT_TOLERANCE);
}

#[test]
fn 실제_app은_snippet을_수락하면_다음_자리와_끝_자리를_원본_snippet_placeholder처럼_표시하고_끝나면_지운다()
 {
    let mut fixture = fixture_with_language(ABBREVIATION, "html");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    wait_for_layout(application, &context, view);
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    let state = application.store.views().get(view).unwrap().clone();
    application
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: ABBREVIATION.len(),
                    head: ABBREVIATION.len(),
                }],
            },
            state.scroll,
            state.folds,
        )
        .unwrap();
    application
        .editor_state
        .editor_completion
        .queue_command(view, taide_native_editor::completion::Command::Trigger);
    wait(application, &context, "Emmet candidate", |application| {
        let completion = &application.editor_state.editor_completion;
        !completion.pending(&application.store, view)
            && completion
                .candidates(&application.store, view)
                .is_some_and(|items| {
                    items.iter().any(|candidate| {
                        candidate.item.detail.as_deref() == Some("Emmet abbreviation")
                    })
                })
    });
    paint(application, &context, Vec::new());
    paint(
        application,
        &context,
        key(egui::Key::Tab, egui::Modifiers::NONE),
    );
    let text = |application: &NativeApplication| {
        application
            .store
            .documents()
            .snapshot(state.document)
            .unwrap()
            .rope
            .to_string()
    };
    assert_eq!(text(application), EXPANDED);
    let marks = |application: &NativeApplication, output: &egui::FullOutput| {
        let geometry = application
            .editor_state
            .surface
            .links
            .geometry(view)
            .unwrap()
            .clone();
        let rects = |color: egui::Color32| {
            output
                .shapes
                .iter()
                .filter_map(|clipped| match &clipped.shape {
                    egui::Shape::Rect(rect) if rect.fill == color => Some(rect.rect),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        let final_lines = rects(egui::Color32::from_rgb(82, 82, 82));
        (
            geometry,
            rects(egui::Color32::from_rgba_unmultiplied(124, 124, 124, 77)),
            final_lines.into_iter().reduce(egui::Rect::union),
        )
    };
    let output = paint(application, &context, Vec::new());
    let (geometry, tabstops, last) = marks(application, &output);
    let stop = |byte| {
        let caret = geometry.caret_rect(byte).unwrap();
        egui::Rect::from_min_size(caret.min, egui::vec2(TABSTOP_WIDTH, geometry.line_height))
    };
    let href = "<a href=\"".len();
    let content = EXPANDED.len() - "</a>".len();
    assert_eq!(tabstops, [stop(href)]);
    let end = geometry.caret_rect(content).unwrap();
    assert_eq!(
        last.expect("끝 자리의 외곽선"),
        egui::Rect::from_min_max(
            end.min - egui::vec2(1.0, 1.0),
            egui::pos2(end.max.x + 1.0, end.max.y + 1.0)
        )
    );
    paint(application, &context, vec![egui::Event::Text("x".into())]);
    let output = paint(application, &context, Vec::new());
    let (geometry, tabstops, _) = marks(application, &output);
    let typed = geometry.caret_rect(href).unwrap().left();
    assert_eq!(tabstops[0].left(), typed);
    assert_eq!(
        tabstops[0].right(),
        geometry.caret_rect(href + 1).unwrap().left(),
        "지금 채우는 자리는 입력한 글자만큼 늘어납니다"
    );
    for _ in ["suggestions", "snippet"] {
        paint(
            application,
            &context,
            key(egui::Key::Escape, egui::Modifiers::NONE),
        );
    }
    let output = paint(application, &context, Vec::new());
    let (_, tabstops, last) = marks(application, &output);
    assert!(tabstops.is_empty() && last.is_none());
}

fn body_text(output: &egui::FullOutput, body: egui::Rect) -> Vec<(String, egui::Pos2, f32)> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if body.contains(text.pos) => Some((
                text.galley.text().to_owned(),
                text.pos,
                text.galley.rect.height(),
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn 실제_app의_한글_조합은_줄_안에서_뒤_글자를_밀고_확정_전에는_문서를_바꾸지_않으며_확정해도_줄이_움직이지_않는다()
 {
    let mut fixture = fixture_with_language(TEXT, "txt");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    wait_for_layout(application, &context, view);
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    let state = application.store.views().get(view).unwrap().clone();
    let caret = "alpha".len();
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
            state.scroll,
            state.folds,
        )
        .unwrap();
    paint(application, &context, Vec::new());
    let area = application
        .editor_state
        .surface
        .links
        .geometry(view)
        .unwrap()
        .rect;
    let preedit = |text: &str| {
        egui::Event::Ime(egui::ImeEvent::Preedit {
            text: text.into(),
            active_range_chars: None,
        })
    };
    let document = |application: &NativeApplication| {
        application
            .store
            .documents()
            .snapshot(state.document)
            .unwrap()
    };
    let before = document(application);
    for (text, line) in [
        ("ㅎ", "alphaㅎ beta"),
        ("하", "alpha하 beta"),
        ("한", "alpha한 beta"),
    ] {
        let output = paint(application, &context, vec![preedit(text)]);
        assert!(
            body_text(&output, area)
                .iter()
                .any(|(shown, ..)| shown == line)
        );
        let after = document(application);
        assert_eq!(after.revision, before.revision);
        assert_eq!(after.rope.to_string(), TEXT);
        assert!(!after.dirty);
        let ime = output.platform_output.ime.unwrap();
        assert_eq!(ime.rect, ime.cursor_rect);
        assert!(area.contains_rect(ime.cursor_rect));
    }
    let composing = paint(application, &context, Vec::new());
    paint(
        application,
        &context,
        vec![
            preedit(""),
            egui::Event::Ime(egui::ImeEvent::Commit("한".into())),
        ],
    );
    let committed = paint(application, &context, Vec::new());
    assert_eq!(body_text(&composing, area), body_text(&committed, area));
    assert_eq!(
        document(application).rope.to_string(),
        "alpha한 beta\ngamma delta\n"
    );
}
