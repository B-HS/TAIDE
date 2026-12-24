use eframe::egui;
use taide_native_editor::view::{Selection, SelectionSet, ViewId};
use taide_native_ui::editor_geometry::EditorGeometry;

use crate::application::NativeApplication;
use crate::application::inlay_hints_tests::{
    Fixture, body_view, fixture_with_language, key, paint, wait,
};

const LINES: usize = 200;
const SETTLE_FRAMES: usize = 20;
const TOOLTIP_FRAMES: usize = 90;
const GEOMETRY_FRAMES: usize = 16;
const COMMAND: egui::Modifiers = egui::Modifiers {
    alt: false,
    ctrl: false,
    shift: false,
    mac_cmd: true,
    command: true,
};
const REPLACE: egui::Modifiers = egui::Modifiers {
    alt: true,
    ..COMMAND
};
const CLOSE_GLYPH: &str = "\u{ea76}";
const COLLAPSED_GLYPH: &str = "\u{eab6}";
const EXPANDED_GLYPH: &str = "\u{eab4}";
const NEXT_GLYPH: &str = "\u{ea9a}";
const TOP_MARGIN: f32 = 4.0;
const FIND_WIDTH: f32 = 419.0;
const FIND_HEIGHT: f32 = 33.0;
const REPLACE_HEIGHT: f32 = 62.0;
const OVERLAY_MARGIN: f32 = 28.0;
const CLOSE_CENTER: egui::Vec2 = egui::vec2(-13.0, 18.0);
const PREVIOUS_GLYPH: &str = "\u{eaa1}";
const CASE_GLYPH: &str = "\u{eab1}";
const WORD_GLYPH: &str = "\u{eb7e}";
const REGEX_GLYPH: &str = "\u{eb38}";
const PRESERVE_GLYPH: &str = "\u{eb2e}";
const SCOPE_GLYPH: &str = "\u{eb85}";
const REPLACE_ONE_GLYPH: &str = "\u{eb3d}";
const REPLACE_ALL_GLYPH: &str = "\u{eb3c}";
const SEARCHED: &str = "foo one\nfoo two\nfoo last\n";
const SEARCH_WORD: &str = "foo";
const SCROLLED: f32 = 400.0;

struct Scene {
    fixture: Fixture,
    context: egui::Context,
    view: ViewId,
}

impl Scene {
    fn new(text: &str) -> Self {
        Self::with_language(text, "txt")
    }

    fn with_language(text: &str, extension: &str) -> Self {
        let fixture = fixture_with_language(text, extension);
        let context = fixture.context.clone();
        let application = fixture.application.as_ref().unwrap();
        let view = body_view(application, &fixture.path, &fixture.tab);
        let mut scene = Self {
            fixture,
            context,
            view,
        };
        for _ in 0..GEOMETRY_FRAMES {
            scene.frame(Vec::new());
        }
        let body = crate::editor_context_menu::body(&scene.context, view).unwrap();
        scene
            .context
            .memory_mut(|memory| memory.request_focus(body));
        scene.frame(Vec::new());
        scene
    }

    fn application(&mut self) -> &mut NativeApplication {
        self.fixture.application.as_mut().unwrap()
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
        let context = self.context.clone();
        paint(self.application(), &context, events)
    }

    fn settle(&mut self) -> egui::FullOutput {
        for _ in 0..SETTLE_FRAMES {
            self.frame(Vec::new());
        }
        self.frame(Vec::new())
    }

    fn press(&mut self, pressed: egui::Key, modifiers: egui::Modifiers) -> egui::FullOutput {
        self.frame(key(pressed, modifiers));
        self.settle()
    }

    fn wait(&mut self, phase: &str, ready: impl Fn(&NativeApplication, ViewId) -> bool) {
        let context = self.context.clone();
        let view = self.view;
        wait(self.application(), &context, phase, |application| {
            ready(application, view)
        });
    }

    fn button(&mut self, position: egui::Pos2, button: egui::PointerButton, pressed: bool) {
        self.frame(vec![egui::Event::PointerButton {
            pos: position,
            button,
            pressed,
            modifiers: egui::Modifiers::NONE,
        }]);
    }

    fn click(&mut self, position: egui::Pos2) -> egui::FullOutput {
        self.click_with(position, egui::PointerButton::Primary, 1)
    }

    fn click_with(
        &mut self,
        position: egui::Pos2,
        button: egui::PointerButton,
        count: usize,
    ) -> egui::FullOutput {
        self.frame(vec![egui::Event::PointerMoved(position)]);
        for _ in 0..count {
            for pressed in [true, false] {
                self.button(position, button, pressed);
            }
        }
        self.settle()
    }

    fn command_click(&mut self, position: egui::Pos2) {
        self.frame(vec![
            egui::Event::ModifiersChanged(COMMAND),
            egui::Event::PointerMoved(position),
        ]);
        for pressed in [true, false] {
            self.frame(vec![egui::Event::PointerButton {
                pos: position,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: COMMAND,
            }]);
        }
        self.frame(vec![egui::Event::ModifiersChanged(egui::Modifiers::NONE)]);
    }

    fn type_text(&mut self, text: &str) -> egui::FullOutput {
        self.frame(vec![egui::Event::Text(text.into())]);
        self.settle()
    }

    fn find(&mut self) -> &taide_native_ui::editor_find::EditorFind {
        let view = self.view;
        &self.application().editor_state.editor_find[&view]
    }

    fn selected(&mut self) -> (usize, usize) {
        let view = self.view;
        let selection = &self
            .application()
            .store
            .views()
            .get(view)
            .unwrap()
            .selection;
        let primary = selection.selections[selection.primary];
        (primary.anchor, primary.head)
    }

    fn content(&mut self) -> String {
        let view = self.view;
        let store = &self.application().store;
        let document = store.views().get(view).unwrap().document;
        store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string()
    }

    fn body(&self) -> egui::Id {
        crate::editor_context_menu::body(&self.context, self.view).unwrap()
    }

    fn focused(&self) -> Option<egui::Id> {
        self.context.memory(|memory| memory.focused())
    }

    fn focus_body(&mut self) {
        let body = self.body();
        self.context.memory_mut(|memory| memory.request_focus(body));
        self.settle();
    }

    fn assert_find_keys_work(&mut self, pressed: &str) {
        let is_regex = self.find().options.is_regex;
        self.press(egui::Key::R, REPLACE);
        assert_eq!(self.find().options.is_regex, !is_regex, "{pressed}: ⌥⌘R");
        self.press(egui::Key::Escape, egui::Modifiers::NONE);
        assert!(!self.find().visible, "{pressed}: Escape");
        assert_eq!(self.focused(), Some(self.body()), "{pressed}: 닫은 뒤 초점");
    }

    fn wheel(&mut self, delta: f32) {
        let center = self.geometry().content_rect.center();
        self.frame(vec![egui::Event::PointerMoved(center)]);
        self.frame(vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, delta),
            phase: egui::TouchPhase::Move,
            modifiers: egui::Modifiers::NONE,
        }]);
        self.settle();
    }

    fn select(&mut self, anchor: usize, head: usize) {
        let view = self.view;
        let store = &mut self.application().store;
        let current = store.views().get(view).unwrap().clone();
        store
            .set_view_state(
                view,
                SelectionSet {
                    primary: 0,
                    selections: vec![Selection { anchor, head }],
                },
                current.scroll,
                current.folds,
            )
            .unwrap();
        self.settle();
    }

    fn geometry(&mut self) -> EditorGeometry {
        let view = self.view;
        self.application()
            .editor_state
            .surface
            .links
            .geometry(view)
            .expect("편집기의 배치")
            .clone()
    }

    fn line_top(&mut self, byte: usize) -> f32 {
        self.geometry()
            .caret_rect(byte)
            .expect("화면에 있는 줄")
            .top()
    }
}

fn lines() -> String {
    (0..LINES).map(|line| format!("line {line:03}\n")).collect()
}

fn line_start(line: usize) -> usize {
    line * "line 000\n".len()
}

fn find_glyph(output: &egui::FullOutput, glyph: &str) -> Option<(egui::Pos2, egui::Color32)> {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text)
                if text.galley.text() == glyph
                    && clipped.clip_rect.is_positive()
                    && clipped.clip_rect.height() < REPLACE_HEIGHT + 1.0 =>
            {
                Some((
                    egui::Rect::from_min_size(text.pos, text.galley.size()).center(),
                    text.fallback_color,
                ))
            }
            _ => None,
        })
}

fn glyph(output: &egui::FullOutput, glyph: &str) -> egui::Pos2 {
    find_glyph(output, glyph)
        .unwrap_or_else(|| panic!("{glyph:?} 를 그리지 않았습니다"))
        .0
}

fn searching(text: &str, open: egui::Modifiers) -> (Scene, egui::FullOutput) {
    let mut scene = Scene::new(text);
    scene.press(egui::Key::F, open);
    let output = scene.type_text(SEARCH_WORD);
    assert_eq!(scene.find().search, SEARCH_WORD);
    (scene, output)
}

fn widget_rect(output: &egui::FullOutput, height: f32) -> egui::Rect {
    let right_top = glyph(output, CLOSE_GLYPH) - CLOSE_CENTER + egui::vec2(0.0, TOP_MARGIN);
    egui::Rect::from_min_max(
        egui::pos2(right_top.x - FIND_WIDTH, right_top.y),
        egui::pos2(right_top.x, right_top.y + height),
    )
}

fn is_between_find_buttons(output: &egui::FullOutput, position: egui::Pos2) -> bool {
    const HALF_BUTTON: f32 = 12.0;
    widget_rect(output, FIND_HEIGHT).contains(position)
        && [(COLLAPSED_GLYPH, CASE_GLYPH), (REGEX_GLYPH, PREVIOUS_GLYPH)]
            .into_iter()
            .any(|(left, right)| {
                let left = glyph(output, left).x + HALF_BUTTON;
                let right = glyph(output, right).x - HALF_BUTTON;
                (left..right).contains(&position.x)
            })
}

fn has_text(output: &egui::FullOutput, text: &str) -> bool {
    output.shapes.iter().any(
        |clipped| matches!(&clipped.shape, egui::Shape::Text(shape) if shape.galley.text() == text),
    )
}

#[test]
fn 실제_app의_찾기_창은_문서_맨_위에서_열어도_줄을_움직이지_않고_위쪽에_창_높이만큼의_빈_구역을_둔다()
 {
    let mut scene = Scene::new(&lines());
    let closed = scene.geometry();
    let top = scene.line_top(0);
    for (modifiers, height) in [(COMMAND, FIND_HEIGHT), (REPLACE, REPLACE_HEIGHT)] {
        scene.press(egui::Key::F, modifiers);
        assert_eq!(scene.geometry().rect, closed.rect);
        assert_eq!(scene.line_top(0), top);
        scene.wheel(500.0);
        assert_eq!(scene.line_top(0), top + height);
        scene.press(egui::Key::Escape, egui::Modifiers::NONE);
        assert_eq!(scene.geometry().rect, closed.rect);
        assert_eq!(scene.line_top(0), top);
    }
}

#[test]
fn 실제_app의_찾기_창은_스크롤한_자리에서_열고_바꾸기_줄을_펼치고_접고_닫아도_보던_줄이_제자리다() {
    const VIEWED_LINE: usize = 60;
    let mut scene = Scene::new(&lines());
    let line_height = scene.geometry().line_height;
    scene.wheel(-line_height * (VIEWED_LINE as f32 - 10.0));
    let viewed = line_start(VIEWED_LINE);
    let top = scene.line_top(viewed);
    let output = scene.press(egui::Key::F, COMMAND);
    assert_eq!(scene.line_top(viewed), top);
    let output = scene.click(glyph(&output, COLLAPSED_GLYPH));
    assert_eq!(scene.line_top(viewed), top);
    let output = scene.click(glyph(&output, EXPANDED_GLYPH));
    assert_eq!(scene.line_top(viewed), top);
    scene.click(glyph(&output, CLOSE_GLYPH));
    assert_eq!(scene.line_top(viewed), top);
}

#[test]
fn 실제_app의_찾기_창은_창_뒤에_가려질_선택이면_원본처럼_스크롤을_그대로_두어_줄을_창_아래로_내린다()
 {
    const SHORT: usize = 10;
    let long = "x".repeat(90);
    let text = format!("{long}\n{long}\n{long}\n{}", lines());
    for (selection, moved) in [
        ((0, 0), 0.0),
        ((0, SHORT), 0.0),
        ((long.len(), long.len()), FIND_HEIGHT),
        ((0, long.len()), FIND_HEIGHT),
        ((0, long.len() + 1), FIND_HEIGHT),
        (((long.len() + 1) * 3, (long.len() + 1) * 3), 0.0),
    ] {
        let mut scene = Scene::new(&text);
        scene.select(selection.0, selection.1);
        let top = scene.line_top(0);
        scene.press(egui::Key::F, COMMAND);
        assert_eq!(scene.line_top(0), top + moved, "{selection:?}");
        scene.press(egui::Key::Escape, egui::Modifiers::NONE);
        assert_eq!(scene.line_top(0), top, "{selection:?}");
    }
}

#[test]
fn 실제_app의_찾기_창은_원본처럼_스크롤바_두_개와_minimap만큼_왼쪽에_놓인다() {
    let mut scene = Scene::new(&lines());
    let geometry = scene.geometry();
    let minimap = geometry.minimap_rect.expect("minimap").width();
    let output = scene.press(egui::Key::F, COMMAND);
    assert_eq!(
        glyph(&output, CLOSE_GLYPH),
        geometry.rect.right_top() - egui::vec2(OVERLAY_MARGIN + minimap, 0.0) + CLOSE_CENTER
    );
    scene
        .application()
        .services
        .state
        .settings
        .write()
        .editor_minimap = false;
    let output = scene.settle();
    assert_eq!(scene.geometry().minimap_rect, None);
    assert_eq!(
        glyph(&output, CLOSE_GLYPH),
        geometry.rect.right_top() - egui::vec2(OVERLAY_MARGIN, 0.0) + CLOSE_CENTER
    );
}

#[test]
fn 실제_app의_찾기_창은_원본처럼_200ms_동안_위에서_내려오고_위로_올라가며_동작_줄이기에서는_바로_바뀐다()
 {
    const HALF_FRAMES: usize = 6;
    let mut scene = Scene::new(&lines());
    let rest = scene.geometry().rect.top() + CLOSE_CENTER.y;
    let height = |output: &egui::FullOutput| {
        find_glyph(output, CLOSE_GLYPH).map(|(position, _)| position.y - rest)
    };
    let hidden = -(FIND_HEIGHT + 10.0);
    scene.frame(key(egui::Key::F, COMMAND));
    let mut opening = Vec::new();
    for _ in 0..HALF_FRAMES {
        opening.push(scene.frame(Vec::new()));
    }
    let half = height(opening.last().unwrap()).expect("내려오는 중인 찾기 창");
    assert!((hidden * 0.7..hidden * 0.3).contains(&half), "{half}");
    assert_eq!(height(&scene.settle()), Some(0.0));
    scene.frame(key(egui::Key::Escape, egui::Modifiers::NONE));
    for _ in 0..HALF_FRAMES - 1 {
        scene.frame(Vec::new());
    }
    let half = height(&scene.frame(Vec::new())).expect("올라가는 중인 찾기 창");
    assert!((hidden * 0.7..hidden * 0.3).contains(&half), "{half}");
    assert_eq!(height(&scene.settle()), None);
    taide_native_ui::css_motion::set_reduced_motion(&scene.context, true);
    scene.frame(key(egui::Key::F, COMMAND));
    assert_eq!(height(&scene.frame(Vec::new())), Some(0.0));
    scene.frame(key(egui::Key::Escape, egui::Modifiers::NONE));
    assert_eq!(height(&scene.frame(Vec::new())), None);
}

#[test]
fn 실제_app은_찾기_창을_닫은_채_옵션_단축키를_누르면_옵션_상자를_편집기_위쪽에_띄운다() {
    const REGEX_GLYPH: &str = "\u{eb38}";
    const REGEX_CENTER: egui::Vec2 = egui::vec2(-10.0, 10.0);
    let mut scene = Scene::new(&lines());
    let geometry = scene.geometry();
    let minimap = geometry.minimap_rect.expect("minimap").width();
    let output = scene.press(egui::Key::R, REPLACE);
    let view = scene.view;
    assert!(
        scene.application().editor_state.editor_find[&view]
            .options
            .is_regex
    );
    assert_eq!(
        glyph(&output, REGEX_GLYPH),
        geometry.rect.right_top() - egui::vec2(OVERLAY_MARGIN + minimap, 0.0) + REGEX_CENTER
    );
}

#[test]
fn 실제_app은_찾기_창이_열린_채_본문에_초점이_있어도_escape로_닫고_alt_enter로_모든_일치를_고른다()
{
    let mut scene = Scene::new(&lines());
    let view = scene.view;
    let body = crate::editor_context_menu::body(&scene.context, view).unwrap();
    scene.press(egui::Key::F, COMMAND);
    scene.frame(vec![egui::Event::Text("line 00".into())]);
    scene.settle();
    scene
        .context
        .memory_mut(|memory| memory.request_focus(body));
    scene.settle();
    scene.press(egui::Key::Enter, egui::Modifiers::ALT);
    let selections = |scene: &mut Scene| {
        let store = &scene.application().store;
        store.views().get(view).unwrap().selection.selections.len()
    };
    assert_eq!(selections(&mut scene), 10);
    scene.press(egui::Key::Escape, egui::Modifiers::NONE);
    assert!(!scene.application().editor_state.editor_find[&view].visible);
}

#[test]
fn 실제_app은_찾기_창이_열린_채_본문에서_누른_찾기_키를_모두_실행한다() {
    const SELECTED_WORD: std::ops::Range<usize> = 20..24;
    let mut scene = Scene::new("foo one\nfoo two\nfoo last\n");
    let view = scene.view;
    let body = crate::editor_context_menu::body(&scene.context, view).unwrap();
    let focus_body = |scene: &mut Scene| {
        scene
            .context
            .memory_mut(|memory| memory.request_focus(body));
        scene.settle();
    };
    let selected = |scene: &mut Scene| {
        let store = &scene.application().store;
        let selection = &store.views().get(view).unwrap().selection;
        let primary = selection.selections[selection.primary];
        (primary.anchor, primary.head)
    };
    let content = |scene: &mut Scene| {
        let store = &scene.application().store;
        let document = store.views().get(view).unwrap().document;
        store
            .documents()
            .snapshot(document)
            .unwrap()
            .rope
            .to_string()
    };
    scene.press(egui::Key::F, REPLACE);
    scene.frame(vec![egui::Event::Text("foo".into())]);
    scene.settle();
    focus_body(&mut scene);
    scene
        .application()
        .editor_state
        .editor_find
        .get_mut(&view)
        .unwrap()
        .replacement = "bar".into();
    assert_eq!(selected(&mut scene), (0, 3));
    scene.press(egui::Key::G, COMMAND);
    assert_eq!(selected(&mut scene), (8, 11));
    scene.press(egui::Key::G, COMMAND | egui::Modifiers::SHIFT);
    assert_eq!(selected(&mut scene), (0, 3));
    scene.press(egui::Key::Num1, COMMAND | egui::Modifiers::SHIFT);
    assert_eq!(content(&mut scene), "bar one\nfoo two\nfoo last\n");
    scene.press(egui::Key::Enter, REPLACE);
    assert_eq!(content(&mut scene), "bar one\nbar two\nbar last\n");
    scene.select(SELECTED_WORD.start, SELECTED_WORD.end);
    focus_body(&mut scene);
    scene.press(egui::Key::E, COMMAND);
    assert_eq!(
        scene.application().editor_state.editor_find[&view].search,
        "last"
    );
    assert!(
        scene.context.memory(|memory| memory.has_focus(body)),
        "⌘E는 초점을 옮기지 않습니다"
    );
    scene.press(egui::Key::F, COMMAND);
    scene.frame(vec![egui::Event::Text("two".into())]);
    scene.settle();
    assert_eq!(
        scene.application().editor_state.editor_find[&view].search,
        "two"
    );
    assert_eq!(content(&mut scene), "bar one\nbar two\nbar last\n");
}

#[test]
fn 실제_app에서_닫은_찾기_창은_다음_이전_일치로_가면_일치_개수와_함께_다시_보이고_초점은_본문에_남는다()
 {
    let mut scene = Scene::new("foo one\nfoo two\nfoo last\n");
    let view = scene.view;
    let body = crate::editor_context_menu::body(&scene.context, view).unwrap();
    scene.press(egui::Key::F, COMMAND);
    scene.frame(vec![egui::Event::Text("foo".into())]);
    scene.settle();
    let head = |scene: &mut Scene| {
        let store = &scene.application().store;
        let selection = &store.views().get(view).unwrap().selection;
        selection.selections[selection.primary].head
    };
    for (pressed, modifiers, expected, count) in [
        (egui::Key::G, COMMAND, 11, "2 of 3"),
        (egui::Key::G, COMMAND | egui::Modifiers::SHIFT, 3, "1 of 3"),
        (egui::Key::F3, egui::Modifiers::NONE, 11, "2 of 3"),
        (egui::Key::F3, egui::Modifiers::SHIFT, 3, "1 of 3"),
    ] {
        let output = scene.press(egui::Key::Escape, egui::Modifiers::NONE);
        assert!(!scene.application().editor_state.editor_find[&view].visible);
        assert!(find_glyph(&output, CLOSE_GLYPH).is_none());
        let output = scene.press(pressed, modifiers);
        assert_eq!(head(&mut scene), expected, "{pressed:?} {modifiers:?}");
        assert!(
            find_glyph(&output, CLOSE_GLYPH).is_some(),
            "{pressed:?} {modifiers:?}"
        );
        assert!(has_text(&output, count), "{pressed:?} {modifiers:?}");
        assert!(
            scene.context.memory(|memory| memory.has_focus(body)),
            "{pressed:?} {modifiers:?}"
        );
    }
}

#[test]
fn 실제_app에서_바꾸기까지_열었다_닫은_찾기_창은_명령_f3으로_다시_열면_바꾸기_줄이_접혀_있다() {
    const WORD: std::ops::Range<usize> = 4..7;
    for (modifiers, head, count) in [
        (COMMAND, 12 + "one".len(), "2 of 3"),
        (COMMAND | egui::Modifiers::SHIFT, 20 + "one".len(), "3 of 3"),
    ] {
        let mut scene = Scene::new("foo one\nbar one\nbaz one\n");
        let view = scene.view;
        scene.press(egui::Key::F, REPLACE);
        let output = scene.settle();
        assert!(find_glyph(&output, EXPANDED_GLYPH).is_some());
        scene.press(egui::Key::Escape, egui::Modifiers::NONE);
        scene.select(WORD.start, WORD.end);

        let output = scene.press(egui::Key::F3, modifiers);
        let find = &scene.application().editor_state.editor_find[&view];
        assert!(find.visible && !find.replace_visible, "{modifiers:?}");
        assert_eq!(find.search, "one");
        assert!(find_glyph(&output, COLLAPSED_GLYPH).is_some());
        assert!(find_glyph(&output, EXPANDED_GLYPH).is_none());
        assert!(has_text(&output, count), "{modifiers:?}");
        let store = &scene.application().store;
        let selection = &store.views().get(view).unwrap().selection;
        assert_eq!(selection.selections[selection.primary].head, head);
        let body = crate::editor_context_menu::body(&scene.context, view).unwrap();
        assert!(scene.context.memory(|memory| memory.has_focus(body)));
    }
}

#[test]
fn 실제_app에서_바꾸기를_열면_원본처럼_선택이_한_줄_안일_때만_바꾸기_칸에_초점을_준다() {
    for (selected, search, replacement) in [
        ((0, 8), "typed", ""),
        ((0, 13), "typed", ""),
        ((4, 7), "one", "typed"),
        ((0, 0), "typed", ""),
    ] {
        let mut scene = Scene::new("foo one\nfoo two\n");
        let view = scene.view;
        scene.select(selected.0, selected.1);
        scene.press(egui::Key::F, REPLACE);
        scene.frame(vec![egui::Event::Text("typed".into())]);
        scene.settle();
        let find = &scene.application().editor_state.editor_find[&view];
        assert_eq!(
            (find.search.as_str(), find.replacement.as_str()),
            (search, replacement),
            "{selected:?}"
        );
    }
}

#[test]
fn 실제_app은_찾기_창과_제안_목록이_함께_열려_있으면_원본처럼_escape로_제안_목록부터_닫는다() {
    const WAIT: std::time::Duration = std::time::Duration::from_secs(10);
    let mut scene = Scene::new(&lines());
    let view = scene.view;
    let body = crate::editor_context_menu::body(&scene.context, view).unwrap();
    scene.press(egui::Key::F, COMMAND);
    scene
        .context
        .memory_mut(|memory| memory.request_focus(body));
    scene.settle();
    let tab = scene.fixture.tab.clone();
    scene.application().editor_state.document_edits.push((
        tab,
        crate::command_registry::DocumentEdit::Completion(
            taide_native_editor::completion::Command::Trigger,
        ),
    ));
    let is_list_open = |scene: &mut Scene| {
        let application = scene.application();
        application
            .editor_state
            .editor_completion
            .request(&application.store, view)
            .is_some()
    };
    let deadline = std::time::Instant::now() + WAIT;
    while !is_list_open(&mut scene) {
        assert!(std::time::Instant::now() < deadline, "제안 목록");
        scene.frame(Vec::new());
        crate::idle_step::idle(&scene.context);
    }
    let is_find_open =
        |scene: &mut Scene| scene.application().editor_state.editor_find[&view].visible;
    scene.press(egui::Key::Escape, egui::Modifiers::NONE);
    assert!(!is_list_open(&mut scene));
    assert!(is_find_open(&mut scene));
    scene.press(egui::Key::Escape, egui::Modifiers::NONE);
    assert!(!is_find_open(&mut scene));
}

#[test]
fn 실제_app의_찾기_창은_편집기_위에_떠서_누름과_스크롤을_본문에_넘기지_않는다() {
    let mut scene = Scene::new(&lines());
    let output = scene.press(egui::Key::F, COMMAND);
    let blank = glyph(&output, CLOSE_GLYPH) - egui::vec2(20.0, 0.0);
    assert!(scene.geometry().rect.contains(blank));
    let view = scene.view;
    let state = |scene: &mut Scene| {
        let current = scene.application().store.views().get(view).unwrap().clone();
        (current.selection, current.scroll)
    };
    let before = state(&mut scene);
    scene.click(blank);
    scene.frame(vec![egui::Event::MouseWheel {
        unit: egui::MouseWheelUnit::Point,
        delta: egui::vec2(0.0, -200.0),
        phase: egui::TouchPhase::Move,
        modifiers: egui::Modifiers::NONE,
    }]);
    scene.settle();
    assert_eq!(state(&mut scene), before);
}

#[test]
fn 실제_app의_찾기_창_단추는_원본처럼_툴팁에_단축키를_붙이고_비활성이면_monaco_기본_회색이다() {
    let mut scene = Scene::new(&lines());
    scene.press(egui::Key::F, COMMAND);
    scene.frame(vec![egui::Event::Text("zzz".into())]);
    let output = scene.settle();
    let (next, color) = find_glyph(&output, NEXT_GLYPH).unwrap();
    assert_eq!(
        color,
        egui::Color32::from_rgba_unmultiplied(0xcc, 0xcc, 0xcc, 0x80)
    );
    for (glyph_text, tooltip) in [
        (NEXT_GLYPH, "Next Match (Enter)"),
        (CLOSE_GLYPH, "Close (Escape)"),
        ("\u{eaa1}", "Previous Match (⇧Enter)"),
        ("\u{eab1}", "Match Case (⌥⌘C)"),
        (COLLAPSED_GLYPH, "Toggle Replace"),
    ] {
        scene.frame(vec![egui::Event::PointerMoved(glyph(&output, glyph_text))]);
        let mut shown = scene.frame(Vec::new());
        for _ in 0..TOOLTIP_FRAMES {
            shown = scene.frame(Vec::new());
        }
        assert!(has_text(&shown, tooltip), "{tooltip}");
        scene.frame(vec![egui::Event::PointerMoved(
            next + egui::vec2(0.0, 300.0),
        )]);
        scene.settle();
    }
    scene
        .application()
        .services
        .state
        .settings
        .write()
        .keymap_overrides = Some(
        r#"[{"actionId":"monaco.editor.action.nextMatchFindAction","key":"j","mods":["mod"]}]"#
            .into(),
    );
    scene.frame(vec![egui::Event::PointerMoved(next)]);
    let mut shown = scene.frame(Vec::new());
    for _ in 0..TOOLTIP_FRAMES {
        shown = scene.frame(Vec::new());
    }
    assert!(has_text(&shown, "Next Match (⌘J)"));
}

#[test]
fn 실제_app에서_다음_일치로_가면_원본처럼_그_줄_전체에_옅은_띠가_생기고_커서를_옮기면_사라진다() {
    let mut scene = Scene::new(&lines());
    let band = egui::Color32::from_rgba_unmultiplied(255, 255, 255, 0x0b);
    let bands = |scene: &mut Scene, output: &egui::FullOutput| {
        let content = scene.geometry().content_rect;
        output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(rect)
                    if rect.fill == band && rect.rect.x_range() == content.x_range() =>
                {
                    Some(rect.rect.top())
                }
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    let output = scene.press(egui::Key::F, COMMAND);
    assert!(bands(&mut scene, &output).is_empty());
    scene.frame(vec![egui::Event::Text("line 005".into())]);
    let output = scene.settle();
    let top = scene.line_top(line_start(5));
    let found = bands(&mut scene, &output);
    assert_eq!(found.len(), 1);
    assert!((found[0] - top).abs() < 4.0, "{found:?} {top}");
    scene.select(0, 0);
    let output = scene.settle();
    assert!(bands(&mut scene, &output).is_empty());
}

#[test]
fn 실제_app에서_낱말을_고르고_찾기를_열면_원본처럼_현재_일치_색과_줄_띠를_아직_칠하지_않는다() {
    let mut scene = Scene::new(&lines());
    scene.select(line_start(3), line_start(3) + "line 003".len());
    let current = scene
        .application()
        .editor_state
        .find_appearance
        .current_match;
    let count = |output: &egui::FullOutput| {
        output
            .shapes
            .iter()
            .filter(
                |clipped| matches!(&clipped.shape, egui::Shape::Rect(rect) if rect.fill == current),
            )
            .count()
    };
    let before = count(&scene.settle());
    let output = scene.press(egui::Key::F, COMMAND);
    assert_eq!(count(&output), before);
    let output = scene.press(egui::Key::Enter, egui::Modifiers::NONE);
    assert_eq!(count(&output), before + 1);
}

#[test]
fn 실제_app의_찾기_창_단추를_마우스로_누른_뒤에도_찾기_키와_escape가_듣는다() {
    for pressed in [
        PREVIOUS_GLYPH,
        NEXT_GLYPH,
        CASE_GLYPH,
        WORD_GLYPH,
        REGEX_GLYPH,
        PRESERVE_GLYPH,
        SCOPE_GLYPH,
        EXPANDED_GLYPH,
        REPLACE_ONE_GLYPH,
        REPLACE_ALL_GLYPH,
    ] {
        let (mut scene, output) = searching(SEARCHED, REPLACE);
        scene.click(glyph(&output, pressed));
        scene.assert_find_keys_work(pressed);
    }
}

#[test]
fn 실제_app의_찾기_창_옵션_단추를_마우스로_누르면_입력_칸의_커서_자리에_이어_쓴다() {
    for (pressed, search, replacement) in [
        (CASE_GLYPH, "foxo", ""),
        (WORD_GLYPH, "foxo", ""),
        (REGEX_GLYPH, "foxo", ""),
        (PRESERVE_GLYPH, "foo", "x"),
    ] {
        for is_from_body in [false, true] {
            let (mut scene, output) = searching(SEARCHED, REPLACE);
            scene.press(egui::Key::ArrowLeft, egui::Modifiers::NONE);
            if is_from_body {
                scene.focus_body();
            }
            scene.click(glyph(&output, pressed));
            scene.type_text("x");
            let find = scene.find();
            assert_eq!(
                (find.search.as_str(), find.replacement.as_str()),
                (search, replacement),
                "{pressed} {is_from_body}"
            );
            assert_eq!(scene.content(), SEARCHED, "{pressed} {is_from_body}");
        }
    }
}

#[test]
fn 실제_app의_찾기_창_동작_단추를_마우스로_누르면_그_단추가_초점을_받아_enter로_다시_실행된다() {
    let (mut scene, output) = searching(SEARCHED, COMMAND);
    assert_eq!(scene.selected(), (0, 3));
    scene.click(glyph(&output, NEXT_GLYPH));
    assert_eq!(scene.selected(), (8, 11));
    scene.press(egui::Key::Enter, egui::Modifiers::NONE);
    assert_eq!(scene.selected(), (16, 19));
    scene.click(glyph(&output, PREVIOUS_GLYPH));
    assert_eq!(scene.selected(), (8, 11));
    scene.press(egui::Key::Enter, egui::Modifiers::NONE);
    assert_eq!(scene.selected(), (0, 3));
    scene.type_text("z");
    assert_eq!(scene.find().search, SEARCH_WORD);
    assert_eq!(scene.content(), SEARCHED);
}

#[test]
fn 실제_app의_찾기_창에서_누른_단추가_비활성이_되어도_찾기_키와_escape가_듣는다() {
    let (mut scene, output) = searching("foobar foobar\n", COMMAND);
    scene.click(glyph(&output, NEXT_GLYPH));
    scene.press(egui::Key::W, REPLACE);
    assert!(scene.find().results().matches.is_empty());
    scene.assert_find_keys_work("일치가 없어진 다음 일치");

    let (mut scene, output) = searching(SEARCHED, REPLACE);
    scene.click(glyph(&output, REPLACE_ALL_GLYPH));
    assert_eq!(scene.content(), SEARCHED.replace(SEARCH_WORD, ""));
    scene.assert_find_keys_work("일치를 모두 바꾼 모두 바꾸기");
}

#[test]
fn 실제_app의_찾기_창_빈_곳을_누르면_본문의_커서와_스크롤과_초점이_그대로다() {
    const EDGE: f32 = 1.5;
    const COUNT_OFFSET: f32 = 50.0;
    let text = lines();
    for (open, height) in [(COMMAND, FIND_HEIGHT), (REPLACE, REPLACE_HEIGHT)] {
        for is_from_body in [false, true] {
            let mut scene = Scene::new(&text);
            scene.press(egui::Key::F, open);
            let output = scene.type_text("line 003");
            let widget = widget_rect(&output, height);
            let count = glyph(&output, PREVIOUS_GLYPH) - egui::vec2(COUNT_OFFSET, 0.0);
            if is_from_body {
                scene.focus_body();
            }
            let view = scene.view;
            let state = |scene: &mut Scene| {
                let current = scene.application().store.views().get(view).unwrap().clone();
                (
                    current.selection,
                    current.scroll,
                    current.folds,
                    scene.focused(),
                )
            };
            let before = state(&mut scene);
            assert_eq!(scene.selected(), (line_start(3), line_start(4) - 1));
            for (name, position) in [
                ("위", egui::pos2(widget.center().x, widget.top() + EDGE)),
                (
                    "아래",
                    egui::pos2(widget.center().x, widget.bottom() - EDGE),
                ),
                (
                    "오른쪽",
                    egui::pos2(widget.right() - EDGE, widget.center().y),
                ),
                ("개수", count),
            ] {
                for (button, clicks) in [
                    (egui::PointerButton::Primary, 1),
                    (egui::PointerButton::Primary, 2),
                    (egui::PointerButton::Secondary, 1),
                ] {
                    scene.click_with(position, button, clicks);
                    assert_eq!(
                        state(&mut scene),
                        before,
                        "{name} {button:?} {clicks} {is_from_body}"
                    );
                }
            }
            scene.assert_find_keys_work("빈 곳");
        }
    }
}

#[test]
fn 실제_app의_본문에서_시작한_끌기는_찾기_창_위에서도_선택을_잇는다() {
    let mut scene = Scene::new(&lines());
    let output = scene.press(egui::Key::F, COMMAND);
    let widget = widget_rect(&output, FIND_HEIGHT);
    let caret = scene.geometry().caret_rect(line_start(5) + 2).unwrap();
    let start = caret.center();
    scene.frame(vec![egui::Event::PointerMoved(start)]);
    scene.button(start, egui::PointerButton::Primary, true);
    let end = egui::pos2(widget.center().x, widget.top() + 2.0);
    scene.frame(vec![egui::Event::PointerMoved(end)]);
    scene.frame(Vec::new());
    scene.button(end, egui::PointerButton::Primary, false);
    scene.settle();
    assert_eq!(scene.selected(), (line_start(5) + 2, line_start(1) - 1));
}

#[test]
fn 실제_app의_찾기_창_크기를_끌어_바꾼_뒤에도_찾기_키와_escape가_듣는다() {
    let (mut scene, output) = searching(SEARCHED, COMMAND);
    let widget = widget_rect(&output, FIND_HEIGHT);
    let sash = egui::pos2(widget.left() + 1.0, widget.center().y);
    scene.frame(vec![egui::Event::PointerMoved(sash)]);
    scene.button(sash, egui::PointerButton::Primary, true);
    let left = sash - egui::vec2(40.0, 0.0);
    scene.frame(vec![egui::Event::PointerMoved(left)]);
    scene.button(left, egui::PointerButton::Primary, false);
    let output = scene.settle();
    let widened = glyph(&output, COLLAPSED_GLYPH).x - glyph(&output, CLOSE_GLYPH).x;
    assert!(widened < CLOSE_CENTER.x - FIND_WIDTH + 40.0, "{widened}");
    scene.click(left);
    scene.assert_find_keys_work("크기 조절");
}

#[test]
fn 실제_app에서_찾기_창을_닫은_채_뜬_옵션_상자를_누르면_옵션만_바뀌고_본문에_이어_쓴다() {
    let mut scene = Scene::new(&lines());
    let output = scene.press(egui::Key::R, REPLACE);
    let is_case = scene.find().options.match_case;
    scene.click(glyph(&output, CASE_GLYPH));
    assert_eq!(scene.find().options.match_case, !is_case);
    assert_eq!(scene.selected(), (0, 0));
    assert_eq!(scene.focused(), Some(scene.body()));
    scene.type_text("x");
    assert_eq!(scene.content(), format!("x{}", lines()));
}

#[test]
fn 실제_app의_찾기_창이_덮은_색_견본은_창을_눌러도_선택기를_열지_않고_창을_닫으면_같은_자리에서_연다()
 {
    const SWATCHES: usize = 12;
    const COLOR: &str = "color: #ff0000; ";
    let line = format!(".a {{ {}}}\n", COLOR.repeat(SWATCHES));
    let mut scene = Scene::with_language(&line.repeat(LINES), "css");
    scene.press(egui::Key::F, COMMAND);
    scene.wheel(-SCROLLED);
    scene.wait("색 견본", |application, view| {
        let geometry = application.editor_state.surface.links.geometry(view);
        geometry.is_some_and(|geometry| !geometry.color_swatches().is_empty())
    });
    let output = scene.settle();
    let covered = scene
        .geometry()
        .color_swatches()
        .into_iter()
        .map(|(_, _, swatch)| swatch.center())
        .filter(|swatch| is_between_find_buttons(&output, *swatch))
        .collect::<Vec<_>>();
    assert!(covered.len() > 1, "{covered:?}");
    let is_picking = |scene: &mut Scene| {
        let view = scene.view;
        let application = scene.application();
        application.editor_state.surface.colors.is_visible(view)
    };
    let opens_picker = |scene: &mut Scene, swatch: egui::Pos2| {
        scene.frame(vec![egui::Event::PointerMoved(swatch)]);
        scene.button(swatch, egui::PointerButton::Primary, true);
        let is_opened = is_picking(scene);
        scene.button(swatch, egui::PointerButton::Primary, false);
        scene.settle();
        is_opened
    };
    for swatch in &covered {
        assert!(!opens_picker(&mut scene, *swatch), "{swatch:?}");
    }
    scene.press(egui::Key::Escape, egui::Modifiers::NONE);
    assert!(!scene.find().visible);
    assert!(opens_picker(&mut scene, covered[0]));
}

#[test]
fn 실제_app의_찾기_창이_덮은_변수는_보조키로_창을_눌러도_정의로_가지_않고_창을_닫으면_같은_자리에서_간다()
 {
    const USES: usize = 12;
    const VARIABLE: &str = "$gap";
    const VARIABLE_CENTER: usize = 2;
    let line = format!(".a {{ {}}}\n", format!("margin: {VARIABLE}; ").repeat(USES));
    let text = format!("{VARIABLE}: 1;\n{}", line.repeat(LINES));
    let mut scene = Scene::with_language(&text, "scss");
    scene.press(egui::Key::F, COMMAND);
    scene.wheel(-SCROLLED);
    scene.wait("내장 정의 공급자", |application, view| {
        let document = application.store.views().get(view).unwrap().document;
        let snapshot = application.store.documents().snapshot(document).unwrap();
        let project = &application.controller.snapshot().projects[0].id;
        application.editor_state.lsp.as_ref().is_some_and(|lsp| {
            !lsp.location_providers(
                project,
                &snapshot,
                taide_native_editor::symbol_locations::Kind::Definition,
            )
            .is_empty()
        })
    });
    let output = scene.settle();
    let geometry = scene.geometry();
    let covered = text
        .match_indices(VARIABLE)
        .filter_map(|(start, _)| geometry.caret_rect(start + VARIABLE_CENTER))
        .map(|caret| caret.center())
        .filter(|variable| is_between_find_buttons(&output, *variable))
        .collect::<Vec<_>>();
    assert!(covered.len() > 1, "{covered:?}");
    let is_requested = |scene: &mut Scene| {
        let view = scene.view;
        let locations = &scene.application().editor_state.editor_locations;
        locations.current(view).is_some()
    };
    let before = scene.selected();
    for variable in &covered {
        scene.command_click(*variable);
        assert!(!is_requested(&mut scene), "{variable:?}");
        assert_eq!(scene.selected(), before, "{variable:?}");
    }
    scene.press(egui::Key::Escape, egui::Modifiers::NONE);
    assert!(!scene.find().visible);
    scene.command_click(covered[0]);
    assert!(is_requested(&mut scene));
    scene.wait("변수의 정의", |application, view| {
        let selection = &application.store.views().get(view).unwrap().selection;
        let primary = selection.selections[selection.primary];
        (primary.anchor, primary.head) == (0, 0)
    });
}

#[test]
fn 실제_app의_찾기_창_닫기_단추를_마우스로_누르면_본문에_초점이_돌아가_찾기_키와_글자를_받는다() {
    for open in [COMMAND, REPLACE] {
        for is_from_body in [false, true] {
            let (mut scene, output) = searching(SEARCHED, open);
            if is_from_body {
                scene.focus_body();
            }
            scene.click(glyph(&output, CLOSE_GLYPH));
            assert!(!scene.find().visible);
            assert_eq!(scene.focused(), Some(scene.body()));
            assert_eq!(scene.selected(), (0, SEARCH_WORD.len()));
            scene.press(egui::Key::R, REPLACE);
            assert!(scene.find().options.is_regex);
            scene.press(egui::Key::Escape, egui::Modifiers::NONE);
            assert_eq!(scene.focused(), Some(scene.body()));
            scene.press(egui::Key::Enter, egui::Modifiers::NONE);
            scene.type_text("x");
            assert_eq!(scene.content(), SEARCHED.replacen(SEARCH_WORD, "foo\nx", 1));
        }
    }
}

#[test]
fn 실제_app의_찾기_창_단추를_마우스로_누른_뒤의_enter는_초점을_받은_칸이나_단추의_일을_한다() {
    let one_replaced = SEARCHED.replacen(SEARCH_WORD, "", 1);
    let two_replaced = SEARCHED.replacen(SEARCH_WORD, "", 2);
    let all_replaced = SEARCHED.replace(SEARCH_WORD, "");
    let state = |scene: &mut Scene| {
        let find = scene.find();
        let toggles = (find.replace_visible, !find.scopes().is_empty());
        (scene.selected(), toggles, scene.content())
    };
    let untouched = |selected: (usize, usize)| (selected, (true, false), SEARCHED.to_owned());
    for (pressed, clicked, entered) in [
        (CASE_GLYPH, untouched((0, 3)), untouched((8, 11))),
        (WORD_GLYPH, untouched((0, 3)), untouched((8, 11))),
        (REGEX_GLYPH, untouched((0, 3)), untouched((8, 11))),
        (NEXT_GLYPH, untouched((8, 11)), untouched((16, 19))),
        (PREVIOUS_GLYPH, untouched((16, 19)), untouched((8, 11))),
        (
            PRESERVE_GLYPH,
            untouched((0, 3)),
            ((5, 8), (true, false), one_replaced.clone()),
        ),
        (
            SCOPE_GLYPH,
            ((0, 3), (true, true), SEARCHED.to_owned()),
            untouched((0, 3)),
        ),
        (
            EXPANDED_GLYPH,
            ((0, 3), (false, false), SEARCHED.to_owned()),
            untouched((0, 3)),
        ),
        (
            REPLACE_ONE_GLYPH,
            ((5, 8), (true, false), one_replaced.clone()),
            ((10, 13), (true, false), two_replaced.clone()),
        ),
        (
            REPLACE_ALL_GLYPH,
            ((0, 0), (true, false), all_replaced.clone()),
            ((0, 0), (true, false), all_replaced.clone()),
        ),
    ] {
        let (mut scene, output) = searching(SEARCHED, REPLACE);
        scene.click(glyph(&output, pressed));
        assert_eq!(state(&mut scene), clicked, "{pressed}: 누름");
        scene.press(egui::Key::Enter, egui::Modifiers::NONE);
        assert_eq!(state(&mut scene), entered, "{pressed}: Enter");
        scene.assert_find_keys_work(pressed);
    }
}
