use std::time::{Duration, Instant};

use eframe::egui;
use serde_json::Value;
use taide_native_editor::view::{Selection, SelectionSet, ViewId};

use crate::application::NativeApplication;
use crate::application::inlay_hints_tests::{
    Fixture, body_view, fixture_with_language, key, paint, wait,
};

const REFERENCE: &str = include_str!("../tests/fixtures/editor-keys-reference.json");
const PLAIN_EXTENSION: &str = "txt";
const STEP_FRAMES: usize = 3;
const TOKEN_DEADLINE: Duration = Duration::from_secs(10);

struct Editor {
    fixture: Fixture,
    context: egui::Context,
    view: ViewId,
}

impl Editor {
    fn new(content: &str, extension: &str) -> Self {
        let mut fixture = fixture_with_language(content, extension);
        let context = fixture.context.clone();
        let path = fixture.path.clone();
        let application = fixture.application.as_mut().unwrap();
        let view = body_view(application, &path, &fixture.tab);
        let document = application.store.views().get(view).unwrap().document;
        wait(application, &context, "editor layout", |application| {
            application
                .editor_state
                .surface
                .links
                .geometry(view)
                .is_some()
        });
        let started = Instant::now();
        while extension != PLAIN_EXTENSION
            && !application
                .editor_state
                .editor_syntax
                .tokens(&application.store, document)
                .is_some_and(|tokens| tokens.lines.has_accurate_tokens(0))
        {
            assert!(started.elapsed() < TOKEN_DEADLINE, "{extension} 토큰");
            eframe::App::logic(application, &context, &mut eframe::Frame::_new_kittest());
            paint(application, &context, Vec::new());
            crate::idle_step::idle(&context);
        }
        let body = crate::editor_context_menu::body(&context, view).unwrap();
        context.memory_mut(|memory| memory.request_focus(body));
        let mut editor = Self {
            fixture,
            context,
            view,
        };
        editor.frames(Vec::new());
        editor
    }

    fn application(&mut self) -> &mut NativeApplication {
        self.fixture.application.as_mut().unwrap()
    }

    fn frames(&mut self, events: Vec<egui::Event>) {
        let context = self.context.clone();
        paint(self.application(), &context, events);
        for _ in 1..STEP_FRAMES {
            paint(self.application(), &context, Vec::new());
        }
    }

    fn press(&mut self, chord: &str) {
        let mut parts = chord.split('+').collect::<Vec<_>>();
        let name = parts.pop().unwrap();
        let has = |modifier| parts.contains(&modifier);
        self.frames(key(
            egui::Key::from_name(name).unwrap(),
            egui::Modifiers {
                alt: has("alt"),
                ctrl: has("ctrl"),
                shift: has("shift"),
                mac_cmd: has("cmd"),
                command: has("cmd"),
            },
        ));
    }

    fn select(&mut self, selections: Vec<Selection>) {
        let view = self.view;
        let store = &mut self.application().store;
        let current = store.views().get(view).unwrap().clone();
        store.break_undo_group(current.document).unwrap();
        store
            .set_view_state(
                view,
                SelectionSet {
                    primary: 0,
                    selections,
                },
                current.scroll,
                current.folds,
            )
            .unwrap();
        self.frames(Vec::new());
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

    fn selections(&mut self) -> Vec<[u64; 2]> {
        let view = self.view;
        let selection = &self
            .application()
            .store
            .views()
            .get(view)
            .unwrap()
            .selection;
        let mut selections = selection
            .selections
            .iter()
            .map(|selection| [selection.anchor as u64, selection.head as u64])
            .collect::<Vec<_>>();
        selections.sort();
        selections
    }
}

fn ranges(value: &Value) -> Vec<[u64; 2]> {
    let mut ranges = value
        .as_array()
        .unwrap()
        .iter()
        .map(|range| [range[0].as_u64().unwrap(), range[1].as_u64().unwrap()])
        .collect::<Vec<_>>();
    ranges.sort();
    ranges
}

#[test]
fn 실제_app은_자동으로_넣은_들여쓰기만_남은_줄을_원본처럼_다음_편집에서_비우고_실행_취소_한_번으로_되돌린다()
 {
    let cases = serde_json::from_str::<Value>(REFERENCE).unwrap();
    let mut differences = Vec::new();
    for case in cases.as_array().unwrap() {
        let extension = match case["language"].as_str().unwrap() {
            "java" => "java",
            _ => PLAIN_EXTENSION,
        };
        let mut editor = Editor::new(case["content"].as_str().unwrap(), extension);
        for step in case["steps"].as_array().unwrap() {
            if let Some(chord) = step["key"].as_str() {
                editor.press(chord);
            }
            for character in step["text"].as_str().unwrap_or_default().chars() {
                editor.frames(vec![egui::Event::Text(character.into())]);
            }
            if !step["select"].is_null() {
                editor.select(
                    ranges(&step["select"])
                        .into_iter()
                        .map(|[anchor, head]| Selection {
                            anchor: anchor as usize,
                            head: head as usize,
                        })
                        .collect(),
                );
            }
            let actual = (editor.content(), editor.selections());
            let expected = (
                step["content"].as_str().unwrap().to_owned(),
                ranges(&step["selections"]),
            );
            if actual != expected {
                differences.push(format!(
                    "{} {}{}: {actual:?} != {expected:?}",
                    case["name"], step["key"], step["text"]
                ));
                break;
            }
        }
    }
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

#[test]
fn 실제_app에서_enter_뒤의_하나_바꾸기는_자동_들여쓰기를_비워도_일치를_건너뛰지_않는다() {
    for (content, steps) in [
        (
            "    alpha\nfoo foo foo\n",
            ["    alpha\n\nx foo foo\n", "    alpha\n\nx x foo\n"],
        ),
        (
            "    alpha\nfoo한글 foo foo\n",
            ["    alpha\n\nx한글 foo foo\n", "    alpha\n\nx한글 x foo\n"],
        ),
    ] {
        let mut editor = Editor::new(content, PLAIN_EXTENSION);
        let line_end = content.find('\n').unwrap();
        editor.select(vec![Selection {
            anchor: line_end,
            head: line_end,
        }]);
        editor.press("Enter");
        editor.press("alt+cmd+F");
        editor.frames(vec![egui::Event::Text("foo".into())]);
        editor.press("alt+cmd+F");
        editor.frames(vec![egui::Event::Text("x".into())]);
        for replaced in steps {
            editor.press("Enter");
            assert_eq!(editor.content(), replaced);
            let next = replaced.find("foo").unwrap() as u64;
            assert_eq!(editor.selections(), [[next, next + "foo".len() as u64]]);
        }
    }
}

#[test]
fn 실제_app에서_사용자가_지정한_컨트롤_키와_제안_목록의_컨트롤_n은_커서_이동보다_먼저다() {
    const CONTENT: &str = "alpha\nalpine\nalps\nal\n";
    const DELETE_LINE_ON_CONTROL_N: &str =
        r#"[{"actionId":"monaco.editor.action.deleteLines","key":"n","mods":["ctrl"]}]"#;
    let caret = CONTENT.len() - 1;
    let at_caret = [[caret as u64; 2]];
    let mut editor = Editor::new(CONTENT, PLAIN_EXTENSION);
    let view = editor.view;
    editor.select(vec![Selection {
        anchor: caret,
        head: caret,
    }]);
    editor.press("ctrl+Space");
    let is_list_open = |application: &NativeApplication| {
        application
            .editor_state
            .editor_completion
            .request(&application.store, view)
            .is_some()
    };
    let context = editor.context.clone();
    wait(editor.application(), &context, "suggestions", is_list_open);
    for chord in ["ctrl+N", "ctrl+P"] {
        editor.press(chord);
        assert!(is_list_open(editor.application()), "{chord}");
        assert_eq!(editor.selections(), at_caret, "{chord}");
    }
    editor.press("Escape");
    assert!(!is_list_open(editor.application()));
    editor.press("ctrl+P");
    assert_ne!(editor.selections(), at_caret);
    editor
        .application()
        .services
        .state
        .settings
        .write()
        .keymap_overrides = Some(DELETE_LINE_ON_CONTROL_N.into());
    editor.frames(Vec::new());
    editor.press("ctrl+N");
    assert_eq!(editor.content(), "alpha\nalpine\nal\n");
}
