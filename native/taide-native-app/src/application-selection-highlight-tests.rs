use super::*;
use crate::application::inlay_hints_tests::{
    body_view, fixture_with_language, fixture_with_view_state, key, paint, wait,
};
use taide_native_editor::view::{Selection, SelectionSet};

const TEXT: &str = "foo bar foo bar\nfoo baz";
const WORD_SESSION_TEXT: &str = "foo bar foo bar\nFoo foobar foo";
const MINIMAP_CANVAS_OPACITY: f32 = 0.9;
const BACKGROUND_OPACITY: f32 = 0.5;

fn select(application: &mut NativeApplication, view: ViewId, anchor: usize, head: usize) {
    application
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection { anchor, head }],
            },
            Default::default(),
            Vec::new(),
        )
        .unwrap();
}

fn filled_rects(output: &egui::FullOutput, color: egui::Color32) -> usize {
    output
        .shapes
        .iter()
        .filter(|shape| matches!(&shape.shape, egui::Shape::Rect(rect) if rect.fill == color))
        .count()
}

fn colors(application: &NativeApplication) -> (egui::Color32, egui::Color32) {
    let colors = application.editor_state.editor_highlight_colors;
    let [red, green, blue, alpha] = colors.selection.to_srgba_unmultiplied();
    let background = egui::Color32::from_rgba_unmultiplied(
        red,
        green,
        blue,
        (f32::from(alpha) * BACKGROUND_OPACITY).round() as u8,
    );
    (
        background,
        colors.minimap.gamma_multiply(MINIMAP_CANVAS_OPACITY),
    )
}

#[test]
fn 실제_app_선택_텍스트의_다른_발생은_본문_배경과_공급자가_없으면_미니맵에_표시된다() {
    let mut fixture = fixture_with_language(TEXT, "txt");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let (background, minimap) = colors(application);
    let before = paint(application, &context, Vec::new());
    assert_eq!(filled_rects(&before, background), 0);
    select(application, view, 0, 5);
    let shown = paint(application, &context, Vec::new());
    assert_eq!(
        application
            .editor_state
            .surface
            .selection_highlight
            .ranges(view),
        Some(&[8..13, 16..21][..])
    );
    assert_eq!(filled_rects(&shown, background), 2);
    assert!(filled_rects(&shown, minimap) >= 1);
    select(application, view, 0, 18);
    let multiline = paint(application, &context, Vec::new());
    assert_eq!(filled_rects(&multiline, background), 0);
    application
        .editor_state
        .editor_find
        .entry(view)
        .or_default()
        .search = "FOO B".into();
    application
        .editor_state
        .editor_find
        .entry(view)
        .or_default()
        .visible = true;
    select(application, view, 0, 5);
    let same_find = paint(application, &context, Vec::new());
    assert_eq!(
        application
            .editor_state
            .surface
            .selection_highlight
            .ranges(view),
        Some(&[][..])
    );
    assert_eq!(filled_rects(&same_find, minimap), 0);
}

#[test]
fn 실제_app_빈_커서에서_시작한_다음_일치_추가는_세션_단어의_다른_발생을_단어_단위_대소문자_구분으로_강조한다()
 {
    let mut fixture = fixture_with_language(WORD_SESSION_TEXT, "txt");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let (background, minimap) = colors(application);
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    select(application, view, 1, 1);
    paint(application, &context, Vec::new());
    let add_next = || {
        key(
            egui::Key::D,
            egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND,
        )
    };
    let selections = |application: &NativeApplication| {
        application
            .store
            .views()
            .get(view)
            .unwrap()
            .selection
            .selections
            .clone()
    };
    paint(application, &context, add_next());
    wait(application, &context, "add next match", |application| {
        selections(application) == vec![Selection { anchor: 0, head: 3 }]
    });
    let first = paint(application, &context, Vec::new());
    assert_eq!(
        application
            .editor_state
            .surface
            .selection_highlight
            .ranges(view),
        Some(&[8..11, 27..30][..])
    );
    assert_eq!(filled_rects(&first, background), 2);
    assert!(filled_rects(&first, minimap) >= 1);
    paint(application, &context, add_next());
    wait(
        application,
        &context,
        "second add next match",
        |application| {
            selections(application)
                == vec![
                    Selection { anchor: 0, head: 3 },
                    Selection {
                        anchor: 8,
                        head: 11,
                    },
                ]
        },
    );
    let second = paint(application, &context, Vec::new());
    let other_occurrence = 27..30;
    assert_eq!(
        application
            .editor_state
            .surface
            .selection_highlight
            .ranges(view),
        Some(&[other_occurrence][..])
    );
    assert_eq!(filled_rects(&second, background), 1);
    select(application, view, 8, 11);
    paint(application, &context, Vec::new());
    assert_eq!(
        application
            .editor_state
            .surface
            .selection_highlight
            .ranges(view),
        Some(&[0..3, 16..19, 20..23, 27..30][..])
    );
}

#[test]
fn 실제_app_문서_하이라이트_공급자가_있으면_선택_발생은_본문_배경만_그리고_미니맵에는_없다() {
    let mut fixture = fixture_with_view_state(
        "--native-highlights",
        false,
        |application, project, document| {
            !application
                .editor_state
                .lsp
                .as_ref()
                .unwrap()
                .highlight_providers(
                    project,
                    &application.store.documents().snapshot(document).unwrap(),
                )
                .is_empty()
        },
        None,
        TEXT,
    );
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let (background, minimap) = colors(application);
    select(application, view, 0, 5);
    let shown = paint(application, &context, Vec::new());
    assert_eq!(
        application
            .editor_state
            .surface
            .selection_highlight
            .ranges(view),
        Some(&[8..13, 16..21][..])
    );
    assert_eq!(filled_rects(&shown, background), 2);
    assert_eq!(filled_rects(&shown, minimap), 0);
}
