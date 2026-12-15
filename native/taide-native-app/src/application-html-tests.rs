use super::super::inlay_hints_tests::{
    body_view, fixture_with_language, paint, quiesce_file_observations, wait,
};
use super::super::selection_ranges_tests::run_palette;
use super::*;
use taide_native_editor::folding::FoldRegion;
use taide_native_editor::html_format;
use taide_native_editor::view::{Selection, SelectionSet};

const HTML: &str = "<div><p>a</p>\n<ul><li>x</li></ul></div>\n";
const PASTED: &str = "<div><p>q</p></div>";
const SAVED: &str = "<div><p>s</p></div>";
const ROWS: usize = 60;
const SCROLL_LINE: usize = 20;
const MAX_SAVE_UNDOS: usize = 4;
const LIMITS: html_format::Limits = html_format::Limits {
    max_bytes: 1 << 20,
    max_output_bytes: 1 << 20,
    max_indent_width: 1024,
    max_tokens: 1 << 20,
    max_depth: 64,
};

fn text(application: &NativeApplication, document: DocumentId) -> String {
    application
        .store
        .documents()
        .snapshot(document)
        .unwrap()
        .rope
        .to_string()
}

fn expected(
    application: &mut NativeApplication,
    document: DocumentId,
    input: &str,
    range: Option<std::ops::Range<usize>>,
) -> String {
    let options = application.save_formatting_options(document).unwrap();
    let edits = html_format::format(
        input,
        range,
        html_format::Options {
            indentation: taide_native_editor::indent::IndentOptions {
                tab_size: options.tab_size,
                insert_spaces: options.insert_spaces,
            },
        },
        LIMITS,
    )
    .unwrap();
    let mut output = input.to_owned();
    for edit in edits.into_iter().rev() {
        output.replace_range(edit.bytes, &edit.text);
    }
    output
}

fn select(application: &mut NativeApplication, view: ViewId, bytes: std::ops::Range<usize>) {
    let state = application.store.views().get(view).unwrap().clone();
    application
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: bytes.start,
                    head: bytes.end,
                }],
            },
            state.scroll,
            state.folds,
        )
        .unwrap();
}

#[test]
fn actual_app의_html은_스마트선택으로_속성값에서_속성까지_확장하고_되돌린다() {
    let source = "<div class=\"foo\">bar</div>\n";
    let mut fixture = fixture_with_language(source, "html");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let start = source.find("class").unwrap();
    let end = source.find('>').unwrap();
    let caret = source.find("oo").unwrap();
    select(application, view, caret..caret);
    paint(application, &context, Vec::new());
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    let mut expansions = 0;
    for _ in 0..MAX_SELECTION_EXPANSIONS {
        let selection = application
            .store
            .views()
            .get(view)
            .unwrap()
            .selection
            .clone();
        paint(
            application,
            &context,
            super::super::inlay_hints_tests::key(egui::Key::ArrowRight, SMART_SELECTION_MODIFIERS),
        );
        wait(application, &context, "html smart select", |application| {
            application.store.views().get(view).unwrap().selection != selection
        });
        expansions += 1;
        let selected = application
            .store
            .views()
            .get(view)
            .unwrap()
            .selection
            .selections[0];
        if (selected.anchor, selected.head) == (start, end) {
            break;
        }
    }
    let selected = application
        .store
        .views()
        .get(view)
        .unwrap()
        .selection
        .selections[0];
    assert_eq!((selected.anchor, selected.head), (start, end));
    for _ in 0..expansions {
        let selection = application
            .store
            .views()
            .get(view)
            .unwrap()
            .selection
            .clone();
        paint(
            application,
            &context,
            super::super::inlay_hints_tests::key(egui::Key::ArrowLeft, SMART_SELECTION_MODIFIERS),
        );
        wait(application, &context, "html smart shrink", |application| {
            application.store.views().get(view).unwrap().selection != selection
        });
    }
    let selected = application
        .store
        .views()
        .get(view)
        .unwrap()
        .selection
        .selections[0];
    assert_eq!((selected.anchor, selected.head), (caret, caret));
}

#[test]
fn actual_app의_html은_요소_심볼로_고정줄과_접기를_공급한다() {
    let source = format!(
        "<div id=\"main\" class=\"box wide\">\n{}</div>\n",
        "  <p>x</p>\n".repeat(ROWS)
    );
    let mut fixture = fixture_with_language(&source, "html");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    wait(
        application,
        &context,
        "built-in html structure",
        |application| {
            let snapshot = application.store.documents().snapshot(document).unwrap();
            application
                .editor_state
                .editor_folding
                .builtin_model(&snapshot)
                .is_some_and(|model| {
                    model.regions()[..]
                        == [FoldRegion {
                            start_line: 0,
                            end_line: ROWS,
                        }]
                })
                && application
                    .editor_state
                    .editor_symbols
                    .builtin_model(&snapshot)
                    .is_some()
        },
    );
    let snapshot = application.store.documents().snapshot(document).unwrap();
    let model = application
        .editor_state
        .editor_symbols
        .builtin_model(&snapshot)
        .unwrap();
    let symbols = model.symbols();
    assert_eq!(symbols.len(), ROWS + 1);
    assert_eq!(symbols[0].name, "div#main.box.wide");
    assert_eq!(symbols[1].name, "p");
    assert_eq!(symbols[1].container_label, "div#main.box.wide");
    assert!(model.sticky_model().is_some());
    application
        .services
        .state
        .settings
        .write()
        .editor_sticky_scroll_enabled = true;
    paint(application, &context, Vec::new());
    let previous = application.store.views().get(view).unwrap().clone();
    let byte = snapshot.rope.line_to_byte(SCROLL_LINE);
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
            taide_native_editor::view::ScrollPosition {
                x: 0.0,
                y: application.editor.appearance.line_height * SCROLL_LINE as f32,
            },
            previous.folds,
        )
        .unwrap();
    paint(application, &context, Vec::new());
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    assert!(
        context
            .read_response(body.with(("sticky-line", 0usize)))
            .is_some(),
        "HTML element scope must stay pinned while its body is scrolled"
    );
}

#[test]
fn actual_app의_html은_외부서버없이_문서_선택_붙여넣기_저장_포맷을_공급한다() {
    let mut fixture = fixture_with_language(HTML, "html");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    run_palette(application, &context, "monaco.editor.action.formatDocument");
    let formatted = expected(application, document, HTML, None);
    assert!(formatted.contains("<p>a</p>\n") && formatted.contains("<li>x</li>"));
    assert_ne!(formatted, HTML);
    wait(
        application,
        &context,
        "html document format",
        |application| text(application, document) == formatted,
    );
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), HTML);
    let start = HTML.find("<ul>").unwrap();
    let end = HTML.find("</div>").unwrap();
    select(application, view, start..end);
    paint(application, &context, Vec::new());
    context.memory_mut(|memory| memory.request_focus(body));
    run_palette(
        application,
        &context,
        "monaco.editor.action.formatSelection",
    );
    let selection = expected(application, document, HTML, Some(start..end));
    assert_ne!(selection, HTML);
    wait(
        application,
        &context,
        "html selection format",
        |application| text(application, document) == selection,
    );
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), HTML);
    let paste = application
        .services
        .state
        .settings
        .read()
        .editor_format_on_paste;
    application
        .services
        .state
        .settings
        .write()
        .editor_format_on_paste = true;
    select(application, view, 0..HTML.len());
    paint(application, &context, Vec::new());
    context.memory_mut(|memory| memory.request_focus(body));
    paint(
        application,
        &context,
        vec![egui::Event::Paste(PASTED.into())],
    );
    let pasted = expected(application, document, PASTED, Some(0..PASTED.len()));
    assert!(pasted.starts_with("<div>\n") && pasted.ends_with("</div>"));
    wait(application, &context, "html paste format", |application| {
        text(application, document) == pasted
    });
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), PASTED);
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), HTML);
    application
        .services
        .state
        .settings
        .write()
        .editor_format_on_paste = paste;
    let flags = {
        let mut settings = application.services.state.settings.write();
        let flags = (
            settings.format_on_save,
            settings.trim_trailing_whitespace_on_save,
            settings.insert_final_newline_on_save,
        );
        settings.format_on_save = true;
        settings.trim_trailing_whitespace_on_save = false;
        settings.insert_final_newline_on_save = false;
        flags
    };
    let current = application.store.documents().snapshot(document).unwrap();
    application
        .store
        .apply(
            document,
            taide_native_editor::store::Transaction {
                revision: current.revision,
                edits: vec![taide_native_editor::document::Edit {
                    bytes: 0..current.rope.len_bytes(),
                    text: SAVED.into(),
                }],
                group: taide_native_editor::document::UndoGroup(1),
                origin: Some(view),
                selection_after: None,
            },
        )
        .unwrap();
    let saved = expected(application, document, SAVED, None);
    assert_ne!(saved, SAVED);
    let snapshot = application.store.save_snapshot(document).unwrap();
    assert!(
        application.submit(HostCommand::Editor(crate::domains::editor::Command::Save {
            path: path.clone(),
            snapshot,
        }))
    );
    wait(application, &context, "html save format", |application| {
        !application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .dirty
            && std::fs::read_to_string(&path).is_ok_and(|text| text == saved)
    });
    assert_eq!(text(application, document), saved);
    for _ in 0..MAX_SAVE_UNDOS {
        if text(application, document) == SAVED {
            break;
        }
        assert!(application.store.undo(document).unwrap());
    }
    assert_eq!(text(application, document), SAVED);
    {
        let mut settings = application.services.state.settings.write();
        settings.format_on_save = flags.0;
        settings.trim_trailing_whitespace_on_save = flags.1;
        settings.insert_final_newline_on_save = flags.2;
    }
}

fn focus_body(application: &mut NativeApplication, context: &egui::Context, view: ViewId) {
    paint(application, context, Vec::new());
    let body = crate::editor_context_menu::body(context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
}

fn candidate_labels(application: &NativeApplication, view: ViewId) -> Vec<String> {
    application
        .editor_state
        .editor_completion
        .candidates(&application.store, view)
        .map(|items| items.iter().map(|item| item.item.label.clone()).collect())
        .unwrap_or_default()
}

#[test]
fn actual_app의_html은_외부서버없이_열린_요소의_닫는태그_완성을_공급하고_수락뒤_undo한다() {
    let source = "<div>text</";
    let accepted = "<div>text</div>";
    let mut fixture = fixture_with_language(source, "html");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    let snapshot = application.store.documents().snapshot(document).unwrap();
    assert!(crate::editor_completion::html::applies(&snapshot));
    assert_eq!(
        crate::editor_completion::html::triggers(&snapshot),
        [".", ":", "<", "\"", "=", "/"]
    );
    select(application, view, source.len()..source.len());
    focus_body(application, &context, view);
    application.editor_state.document_edits.push((
        fixture.tab.clone(),
        DocumentEdit::Completion(taide_native_editor::completion::Command::Trigger),
    ));
    paint(application, &context, Vec::new());
    wait(
        application,
        &context,
        "html close tag candidate",
        |application| candidate_labels(application, view).contains(&"/div".to_owned()),
    );
    assert!(
        application
            .editor_state
            .editor_completion
            .groups(&application.store, view)
            .unwrap()
            .values()
            .any(|group| group.provider == crate::editor_html::provider())
    );
    let candidates = application
        .editor_state
        .editor_completion
        .candidates(&application.store, view)
        .unwrap();
    let close = candidates
        .iter()
        .find(|candidate| candidate.item.label == "/div")
        .cloned()
        .unwrap();
    assert_eq!(close.text(), "/div>");
    assert!(!close.is_snippet());
    assert_eq!(close.replace, source.len() - 1..source.len());
    assert_eq!(candidates[0].item.label, "/div");
    paint(application, &context, Vec::new());
    paint(
        application,
        &context,
        super::super::inlay_hints_tests::key(egui::Key::Tab, egui::Modifiers::NONE),
    );
    assert_eq!(text(application, document), accepted);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), source);
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), source);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn actual_app의_html_내장_완성_hover는_readonly_large_untitled_조건을_따른다() {
    let source = "<div>a</div>\n<p>text</";
    let end_tag = source.find("</div>").unwrap() + "</".len();
    super::assert_builtin_readonly_large_and_untitled(super::BuiltinCase {
        language: "html",
        source,
        hover: end_tag..end_tag + "div".len(),
        completion: source.len(),
        candidate: "/p",
        provider: crate::editor_html::provider(),
        applies: crate::editor_completion::html::applies,
    });
}

#[test]
fn actual_app의_html은_외부서버없이_태그_설명과_문자참조_hover를_공급한다() {
    let source = "<div title=\"x\">a &amp; b</div>\n";
    let mut fixture = fixture_with_language(source, "html");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    let snapshot = application.store.documents().snapshot(document).unwrap();
    assert_eq!(
        crate::editor_documentation::providers(
            application.editor_state.lsp.as_ref(),
            &fixture.project,
            &snapshot,
            crate::editor_documentation::Kind::Hover
        ),
        std::collections::HashSet::from([crate::editor_html::provider()])
    );
    let end_tag = source.rfind("div").unwrap();
    super::show_json_hover(
        application,
        &context,
        &fixture.tab,
        view,
        end_tag + 1,
        "html end tag hover",
    );
    let end_tag_name = end_tag..end_tag + "div".len();
    assert_eq!(
        super::json_hover_ranges(application, view),
        Some(vec![end_tag_name])
    );
    let output = paint(application, &context, Vec::new());
    assert!(super::super::inlay_hints_tests::text_contains(
        &output,
        "The div element has no special meaning"
    ));
    let entity = source.find("amp;").unwrap();
    super::show_json_hover(
        application,
        &context,
        &fixture.tab,
        view,
        entity + 1,
        "html entity hover",
    );
    let entity_name = entity..entity + "amp;".len();
    assert_eq!(
        super::json_hover_ranges(application, view),
        Some(vec![entity_name])
    );
    let output = paint(application, &context, Vec::new());
    assert!(super::super::inlay_hints_tests::text_contains(
        &output,
        "unicode equivalent 'U+0026'"
    ));
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn actual_app의_html은_외부서버없이_시작태그_이름에서_끝태그_이름까지_하이라이트한다() {
    let source = "<div><p>a</p></div>\n";
    let mut fixture = fixture_with_language(source, "html");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    select(application, view, 2..2);
    focus_body(application, &context, view);
    let display = |application: &NativeApplication| {
        application.editor_state.editor_highlights.display(
            &application.store,
            egui::ViewportId::ROOT,
            view,
            application.editor_state.editor_highlight_colors,
        )
    };
    wait(
        application,
        &context,
        "html built-in highlights",
        |application| display(application).is_some_and(|display| !display.layer.items().is_empty()),
    );
    let end_tag = source.rfind("div").unwrap();
    let inline = display(application)
        .unwrap()
        .layer
        .items()
        .iter()
        .filter_map(|item| match item.kind {
            taide_native_editor::decoration::DecorationKind::Inline(style) => {
                Some((item.bytes.clone(), style.background))
            }
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        inline
            .iter()
            .map(|(bytes, _)| bytes.clone())
            .collect::<Vec<_>>(),
        [1..4, end_tag..end_tag + "div".len()]
    );
    assert_eq!(inline[0].1, inline[1].1);
}

#[test]
fn actual_app의_html은_외부서버없이_f2로_시작태그와_끝태그_이름을_함께_바꾸고_undo_한번에_되돌린다()
{
    let source = "<div><p>a</p></div>\n";
    let renamed = "<section><p>a</p></section>\n";
    let mut fixture = fixture_with_language(source, "html");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    select(application, view, 2..2);
    focus_body(application, &context, view);
    paint(
        application,
        &context,
        super::super::inlay_hints_tests::key(egui::Key::F2, egui::Modifiers::NONE),
    );
    wait(
        application,
        &context,
        "html built-in rename prepared",
        |application| {
            application
                .editor_state
                .editor_rename
                .state
                .prepared()
                .is_some_and(|(_, prepared)| {
                    prepared.name == "div" && prepared.provider == crate::editor_html::provider()
                })
        },
    );
    paint(application, &context, Vec::new());
    let mut events = vec![egui::Event::Text("section".into())];
    events.extend(super::super::inlay_hints_tests::key(
        egui::Key::Enter,
        egui::Modifiers::NONE,
    ));
    paint(application, &context, events);
    wait(
        application,
        &context,
        "html built-in rename applied",
        |application| text(application, document) == renamed,
    );
    assert!(
        application.failure_log.logged.is_empty(),
        "{:?}",
        application.failure_log.logged
    );
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), source);
}

const LINKED_HTML: &str = "<a href=\"https://example.com/page\">x</a>\n<p>see https://example.com/plain</p>\n<a href=\"#top\">up</a> <img src=\"foo bar:baz\">\n<div id=\"top\">t</div>\n";
const LINK_FRAME: egui::Vec2 = egui::vec2(1000.0, 700.0);
const COMMAND: egui::Modifiers = egui::Modifiers {
    alt: false,
    ctrl: false,
    shift: false,
    mac_cmd: true,
    command: true,
};

fn modified_frame(
    application: &mut NativeApplication,
    context: &egui::Context,
    events: Vec<egui::Event>,
) -> egui::FullOutput {
    eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, LINK_FRAME)),
            events: std::iter::once(egui::Event::ModifiersChanged(COMMAND))
                .chain(events)
                .collect(),
            ..Default::default()
        },
        |ui| eframe::App::ui(application, ui, &mut eframe::Frame::_new_kittest()),
    );
    output.textures_delta.clear();
    output
}

fn command_click(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
    bytes: std::ops::Range<usize>,
) -> egui::FullOutput {
    let center = application
        .editor_state
        .surface
        .links
        .geometry(view)
        .and_then(|geometry| geometry.range_rects(bytes).first().copied())
        .unwrap()
        .center();
    let press = |pressed| egui::Event::PointerButton {
        pos: center,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: COMMAND,
    };
    modified_frame(
        application,
        context,
        vec![egui::Event::PointerMoved(center)],
    );
    modified_frame(application, context, vec![press(true)]);
    modified_frame(application, context, vec![press(false)])
}

fn opened_urls(output: &egui::FullOutput) -> Vec<String> {
    output
        .platform_output
        .commands
        .iter()
        .filter_map(|command| match command {
            egui::OutputCommand::OpenUrl(open) => Some(open.url.clone()),
            _ => None,
        })
        .collect()
}

fn span(text: &str, needle: &str) -> std::ops::Range<usize> {
    let start = text.find(needle).unwrap();
    start..start + needle.len()
}

fn expected_links(uri: &str) -> Vec<(std::ops::Range<usize>, Option<String>)> {
    let id = LINKED_HTML.find("\"top\"").unwrap();
    let line_start = LINKED_HTML[..id].rfind('\n').unwrap() + 1;
    let line = LINKED_HTML[..id].matches('\n').count() + 1;
    vec![
        (
            span(LINKED_HTML, "https://example.com/page"),
            Some("https://example.com/page".into()),
        ),
        (
            span(LINKED_HTML, "https://example.com/plain"),
            Some("https://example.com/plain".into()),
        ),
        (
            span(LINKED_HTML, "#top"),
            Some(format!("{uri}#{line},{}", id - line_start + 1)),
        ),
        (span(LINKED_HTML, "foo bar:baz"), None),
    ]
}

#[test]
fn actual_app의_html은_경로_속성_링크를_기본_링크와_합쳐_보이고_cmd_클릭으로_url과_같은_문서_id_위치를_연다()
 {
    let mut fixture = fixture_with_language(LINKED_HTML, "html");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    quiesce_file_observations(application, &context, &fixture.project);
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    let uri = url::Url::from_file_path(&path).unwrap().to_string();
    let expected = expected_links(&uri);
    assert_eq!(
        taide_native_editor::link_computer::compute(
            &application
                .store
                .documents()
                .snapshot(document)
                .unwrap()
                .rope
        )
        .len(),
        2,
        "기본 링크 공급자는 http(s) 두 개만 찾습니다"
    );
    wait(application, &context, "html links", |application| {
        application
            .editor_state
            .surface
            .links
            .links(document)
            .as_ref()
            == Some(&expected)
    });
    let page = command_click(
        application,
        &context,
        view,
        span(LINKED_HTML, "https://example.com/page"),
    );
    assert_eq!(
        opened_urls(&page),
        vec!["https://example.com/page".to_owned()]
    );
    let missing = command_click(
        application,
        &context,
        view,
        span(LINKED_HTML, "foo bar:baz"),
    );
    assert!(opened_urls(&missing).is_empty());
    select(application, view, 0..0);
    let local = command_click(application, &context, view, span(LINKED_HTML, "#top"));
    assert!(opened_urls(&local).is_empty());
    let id = LINKED_HTML.find("\"top\"").unwrap();
    wait(application, &context, "local id link", |application| {
        application
            .store
            .views()
            .get(view)
            .is_some_and(|state| state.selection.selections[state.selection.primary].head == id)
    });
    let observe = |application: &mut NativeApplication, content: &str, tier, read_only| {
        application
            .store
            .observe_file(
                document,
                std::path::Path::new(&path),
                taide_model::file::OpenedFile {
                    path: path.clone(),
                    content: content.into(),
                    language_id: "html".into(),
                    byte_size: content.len().try_into().unwrap(),
                    line_count: content.lines().count().try_into().unwrap(),
                    tier,
                    read_only,
                    encoding_lossy: false,
                    modified_ms: 0.0,
                    editor_config: Default::default(),
                },
            )
            .unwrap();
    };
    observe(
        application,
        &format!("{LINKED_HTML}\n"),
        taide_model::file::FileSizeTier::Large,
        false,
    );
    let default_links = expected[..2].to_vec();
    wait(application, &context, "large html links", |application| {
        application
            .editor_state
            .surface
            .links
            .links(document)
            .as_ref()
            == Some(&default_links)
    });
    observe(
        application,
        &format!("{LINKED_HTML}\n\n"),
        taide_model::file::FileSizeTier::Normal,
        true,
    );
    wait(
        application,
        &context,
        "readonly html links",
        |application| {
            application
                .editor_state
                .surface
                .links
                .links(document)
                .as_ref()
                == Some(&expected)
        },
    );
    let readonly = command_click(
        application,
        &context,
        view,
        span(LINKED_HTML, "https://example.com/page"),
    );
    assert_eq!(
        opened_urls(&readonly),
        vec!["https://example.com/page".to_owned()]
    );
    let pane = application.controller.snapshot().layouts[&fixture.project]
        .focused_pane
        .clone();
    let (tab, untitled_document, untitled_view) = super::new_untitled(
        application,
        &context,
        &fixture.project,
        &pane,
        LINKED_HTML,
        "html",
    );
    let untitled_uri = format!("untitled:{tab}");
    let untitled = expected_links(&untitled_uri);
    wait(
        application,
        &context,
        "untitled html links",
        |application| {
            application
                .editor_state
                .surface
                .links
                .links(untitled_document)
                .as_ref()
                == Some(&untitled)
        },
    );
    select(application, untitled_view, 0..0);
    let untitled_local = command_click(
        application,
        &context,
        untitled_view,
        span(LINKED_HTML, "#top"),
    );
    assert!(opened_urls(&untitled_local).is_empty());
    let untitled_state = application.store.views().get(untitled_view).unwrap();
    assert_eq!(
        untitled_state.selection.selections[untitled_state.selection.primary].head,
        id
    );
    assert!(application.submit(HostCommand::Editor(
        crate::domains::editor::Command::CloseTab {
            tab: tab.clone(),
            discard: true,
        }
    )));
    wait(application, &context, "closed html links", |application| {
        !application.untitled.contains_key(&tab)
            && !application
                .editor_state
                .surface
                .links
                .has_document(untitled_document)
    });
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

pub(super) fn open_peek(
    application: &mut NativeApplication,
    context: &egui::Context,
    tab: &TabId,
    owner: ViewId,
    language: &str,
) -> (ViewId, DocumentId) {
    application.editor_state.document_edits.push((
        tab.clone(),
        DocumentEdit::Location(taide_native_editor::symbol_locations::Command::Request {
            kind: taide_native_editor::symbol_locations::Kind::Definition,
            mode: taide_native_editor::symbol_locations::Mode::Peek,
        }),
    ));
    wait(application, context, "peek open", |application| {
        application
            .editor_state
            .editor_locations
            .current(owner)
            .is_some_and(|session| session.preview.is_some())
    });
    let preview = application
        .editor_state
        .editor_locations
        .current(owner)
        .unwrap()
        .preview
        .unwrap();
    let document = application.store.views().get(preview).unwrap().document;
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .metadata
            .language_id,
        language
    );
    (preview, document)
}

pub(super) fn trigger_builtin_completion(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
    provider: crate::editor_symbols::ProviderIdentity,
    label: &str,
) {
    let body = crate::editor_context_menu::body(context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    application
        .editor_state
        .editor_completion
        .queue_command(view, taide_native_editor::completion::Command::Trigger);
    wait(
        application,
        context,
        "built-in peek completion",
        |application| {
            application
                .editor_state
                .editor_completion
                .groups(&application.store, view)
                .is_some_and(|groups| groups.values().any(|group| group.provider == provider))
                && application
                    .editor_state
                    .editor_completion
                    .candidates(&application.store, view)
                    .is_some_and(|items| {
                        items.iter().any(|candidate| candidate.item.label == label)
                    })
        },
    );
}

pub(super) fn close_peek_cancels_completion(
    application: &mut NativeApplication,
    context: &egui::Context,
    tab: &TabId,
    owner: ViewId,
    preview: ViewId,
) {
    let body = crate::editor_context_menu::body(context, preview).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    application
        .editor_state
        .editor_completion
        .queue_command(preview, taide_native_editor::completion::Command::Trigger);
    wait(
        application,
        context,
        "peek completion again",
        |application| {
            application
                .editor_state
                .editor_completion
                .request(&application.store, preview)
                .is_some()
        },
    );
    let pending = application
        .editor_state
        .editor_completion
        .request(&application.store, preview)
        .unwrap()
        .clone();
    application.editor_state.document_edits.push((
        tab.clone(),
        DocumentEdit::Location(taide_native_editor::symbol_locations::Command::Close),
    ));
    wait(application, context, "peek closed", |application| {
        application
            .editor_state
            .editor_locations
            .current(owner)
            .is_none()
            && pending.is_cancelled()
    });
    assert!(
        application
            .editor_state
            .editor_completion
            .request(&application.store, preview)
            .is_none()
    );
    eframe::App::on_exit(application);
    application.runtime.block_on(async {
        application.services.tasks.shutdown().await;
    });
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn actual_app의_html_peek는_내장_완성과_hover를_공급하고_닫으면_완성요청을_취소한다() {
    let source = "<div>a</div>\n<p>text</";
    let accepted = format!("{source}p>");
    let mut fixture = super::super::inlay_hints_tests::fixture_with_peek(
        "--native-locations-cross-file-emmet",
        "peek.html",
        source,
    );
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let peek_path = fixture.peek_path.clone();
    let application = fixture.application.as_mut().unwrap();
    let owner = body_view(application, &path, &fixture.tab);
    let (preview, document) = open_peek(application, &context, &fixture.tab, owner, "html");
    select(application, preview, source.len()..source.len());
    trigger_builtin_completion(
        application,
        &context,
        preview,
        crate::editor_html::provider(),
        "/p",
    );
    assert_eq!(
        application
            .editor_state
            .editor_completion
            .request(&application.store, preview)
            .unwrap()
            .owner,
        owner
    );
    paint(
        application,
        &context,
        super::super::inlay_hints_tests::key(egui::Key::Tab, egui::Modifiers::NONE),
    );
    assert_eq!(text(application, document), accepted);
    assert_eq!(std::fs::read_to_string(&peek_path).unwrap(), source);
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), source);
    let end_tag = source.find("</div>").unwrap() + "</".len();
    select(application, preview, end_tag + 1..end_tag + 1);
    let body = crate::editor_context_menu::body(&context, preview).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    let command = egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND;
    paint(
        application,
        &context,
        super::super::inlay_hints_tests::key(egui::Key::K, command),
    );
    paint(
        application,
        &context,
        super::super::inlay_hints_tests::key(egui::Key::I, command),
    );
    let end_tag_name = end_tag..end_tag + "div".len();
    wait(application, &context, "HTML peek hover", |application| {
        super::json_hover_ranges(application, preview) == Some(vec![end_tag_name.clone()])
    });
    close_peek_cancels_completion(application, &context, &fixture.tab, owner, preview);
}
