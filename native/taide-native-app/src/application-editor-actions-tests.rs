use crate::application::NativeApplication;
use crate::application::inlay_hints_tests::{
    body_view, fixture_with_language, fixture_with_view_state, key, paint, text_contains, wait,
};
use crate::application::selection_ranges_tests::run_palette;
use crate::host::HostBridge;
use eframe::egui;
use std::collections::BTreeSet;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use taide_model::ids::{ProjectId, TabId};
use taide_model::layout::TabKind;
use taide_native_editor::view::{Selection, SelectionSet, ViewId};

const TEXT: &str = "let value = 5;\nlet flag = true;\n";
const VALUE_CARET: usize = 12;
const GOTO_LINE: &str = "monaco.editor.action.gotoLine";
const QUICK_OUTLINE: &str = "monaco.editor.action.quickOutline";
const REPLACE_NEXT: &str = "monaco.editor.action.inPlaceReplace.down";
const TAB_FOCUS: &str = "monaco.editor.action.toggleTabFocusMode";
const PASTE_AS_TEXT: &str = "monaco.editor.action.pasteAsText";
const PASTE_AS: &str = "monaco.editor.action.pasteAs";
const COPY_HIGHLIGHTED: &str = "monaco.editor.action.clipboardCopyWithSyntaxHighlightingAction";
const OPEN_KEYBINDINGS: &str = "keybindings.open";
const GO_TO_LOCATION: &str = "monaco.editor.action.goToLocation";
const COPY_IME_DEBUG: &str = "terminal.copyImeDebug";
const PERF_SNAPSHOT: &str = "app.showPerfSnapshot";
const PASTED: &str = "pasted";
const HTML_PREFIX: &str = "<div style=\"color: ";
const HTML_WHITE_SPACE: &str = "white-space: pre;";
const SPAN_COLOR_PREFIX: &str = "<span style=\"color: ";
const KEYWORD_SPAN_END: &str = ">let</span>";
const HEX_COLOR_LENGTH: usize = 7;
const SPAN_FIELDS: usize = 2;
const SETTLE_DEADLINE: Duration = Duration::from_secs(10);
const AI_PREFIX: &str = "let value = ";
const AI_GENERATED: &str = "native_generated";
const AI_MODEL: &str = "fixture";
const COMMAND_SHIFT: egui::Modifiers = egui::Modifiers {
    shift: true,
    mac_cmd: true,
    command: true,
    ..egui::Modifiers::NONE
};
const COMMAND: egui::Modifiers = egui::Modifiers {
    mac_cmd: true,
    command: true,
    ..egui::Modifiers::NONE
};
const CONTROL: egui::Modifiers = egui::Modifiers {
    ctrl: true,
    ..egui::Modifiers::NONE
};
const CONTROL_SHIFT: egui::Modifiers = egui::Modifiers {
    ctrl: true,
    shift: true,
    ..egui::Modifiers::NONE
};

fn focus_body(application: &mut NativeApplication, context: &egui::Context, view: ViewId) {
    paint(application, context, Vec::new());
    let id = crate::editor_context_menu::body(context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(id));
    paint(application, context, Vec::new());
}

fn select(application: &mut NativeApplication, view: ViewId, anchor: usize, head: usize) {
    let current = application.store.views().get(view).unwrap().clone();
    application
        .store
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

fn palette_query(application: &NativeApplication) -> String {
    application
        .commands_state
        .palette
        .inspection()
        .query
        .clone()
}

fn untitled_tabs(application: &NativeApplication, project: &ProjectId) -> Vec<TabId> {
    let layouts = application.services.state.layouts.read();
    layouts
        .get(project)
        .into_iter()
        .flat_map(taide_layout::service::all_roots)
        .flat_map(crate::tabs::tabs_in)
        .filter(|tab| matches!(tab.kind, TabKind::Untitled { .. }))
        .map(|tab| tab.id.clone())
        .collect()
}

fn text_centers(output: &egui::FullOutput, value: &str) -> Vec<egui::Pos2> {
    output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::Shape::Text(text) if text.galley.text() == value => {
                Some(text.pos + text.galley.size() * 0.5)
            }
            _ => None,
        })
        .collect()
}

fn first_token_color(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
) -> String {
    let document = application.store.views().get(view).unwrap().document;
    let started = Instant::now();
    while started.elapsed() < SETTLE_DEADLINE {
        eframe::App::logic(application, context, &mut eframe::Frame::_new_kittest());
        paint(application, context, Vec::new());
        let revision = application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .revision;
        if let Some(tokens) = application
            .editor_state
            .editor_syntax
            .tokens(&application.store, document)
            && tokens.revision == revision
            && tokens.lines.has_accurate_tokens(0)
            && let Some([_, style]) = tokens.lines.spans(0).as_chunks::<SPAN_FIELDS>().0.first()
        {
            let [red, green, blue, _] = tokens.styles.style(*style).foreground;
            return format!("#{red:02x}{green:02x}{blue:02x}");
        }
        crate::idle_step::idle(context);
    }
    panic!("syntax tokens of {document:?} were not ready");
}

fn click(application: &mut NativeApplication, context: &egui::Context, position: egui::Pos2) {
    for pressed in [true, false] {
        paint(
            application,
            context,
            vec![
                egui::Event::PointerMoved(position),
                egui::Event::PointerButton {
                    pos: position,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
    }
}

#[derive(Default)]
struct Clipboard {
    text: Mutex<String>,
    plain: Mutex<Vec<String>>,
    html: Mutex<Vec<(String, String)>>,
}

fn inject_clipboard(
    application: &mut NativeApplication,
    context: &egui::Context,
) -> Arc<Clipboard> {
    let clipboard = Arc::new(Clipboard::default());
    let (writer, reader, html_writer) = (clipboard.clone(), clipboard.clone(), clipboard.clone());
    let repaint = context.clone();
    let runtime = application.runtime.handle().clone();
    runtime.block_on(async {
        let bridge = HostBridge::connect_with_html_clipboard_ports(
            application.services.clone(),
            Arc::new(move || repaint.request_repaint()),
            Arc::new(move |text| {
                writer.plain.lock().unwrap().push(text.into());
                Ok(())
            }),
            Arc::new(move || Ok(reader.text.lock().unwrap().clone())),
            Arc::new(move |html, text| {
                html_writer
                    .html
                    .lock()
                    .unwrap()
                    .push((html.into(), text.into()));
                Ok(())
            }),
            Some(crate::host::Terminals {
                tabs: application.terminal_agent_state.terminals.clone(),
                environment: crate::terminal_environment::provider(),
            }),
        )
        .unwrap();
        let old = application.bridge.replace(bridge).unwrap();
        old.disconnect().await.unwrap();
    });
    clipboard
}

#[test]
fn 실제_app_go_to_line과_symbol은_팔레트와_원본_기본_키로_콜론과_골뱅이_모드를_연다() {
    let mut fixture = fixture_with_language(TEXT, "txt");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    for (command, query) in [(GOTO_LINE, ":"), (QUICK_OUTLINE, "@")] {
        focus_body(application, &context, view);
        run_palette(application, &context, command);
        paint(application, &context, Vec::new());
        assert!(application.commands_state.palette.is_open(), "{command}");
        assert_eq!(palette_query(application), query, "{command}");
        application.commands_state.palette.dismiss(&context);
        paint(application, &context, Vec::new());
    }
    for (shortcut, modifiers, query) in [
        (egui::Key::G, CONTROL, ":"),
        (egui::Key::O, COMMAND_SHIFT, "@"),
    ] {
        focus_body(application, &context, view);
        paint(application, &context, key(shortcut, modifiers));
        paint(application, &context, Vec::new());
        assert!(application.commands_state.palette.is_open(), "{shortcut:?}");
        assert_eq!(palette_query(application), query, "{shortcut:?}");
        application.commands_state.palette.dismiss(&context);
        paint(application, &context, Vec::new());
    }
}

#[test]
fn 실제_app_in_place_replace는_팔레트와_원본_기본_키로_값을_바꾸고_짧은_강조를_남긴다() {
    let mut fixture = fixture_with_language(TEXT, "txt");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    select(application, view, VALUE_CARET, VALUE_CARET);
    focus_body(application, &context, view);
    run_palette(application, &context, REPLACE_NEXT);
    wait(application, &context, REPLACE_NEXT, |application| {
        text(application, view) == "let value = 6;\nlet flag = true;\n"
    });
    let replaced = application
        .editor_state
        .surface
        .value_replacements
        .get(&view)
        .unwrap();
    assert_eq!(replaced.bytes, VALUE_CARET..VALUE_CARET + 1);
    focus_body(application, &context, view);
    paint(application, &context, key(egui::Key::Comma, COMMAND_SHIFT));
    wait(
        application,
        &context,
        "replace previous key",
        |application| text(application, view) == TEXT,
    );
    let flag = TEXT.find("true").unwrap();
    select(application, view, flag, flag);
    focus_body(application, &context, view);
    paint(application, &context, key(egui::Key::Period, COMMAND_SHIFT));
    wait(application, &context, "replace next key", |application| {
        text(application, view) == "let value = 5;\nlet flag = false;\n"
    });
}

#[test]
fn 실제_app_tab_focus_모드는_팔레트와_원본_기본_키로_창_값을_뒤집는다() {
    let mut fixture = fixture_with_language(TEXT, "txt");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    assert!(!taide_native_ui::editor_surface::is_tab_focus_mode(
        &context
    ));
    focus_body(application, &context, view);
    run_palette(application, &context, TAB_FOCUS);
    paint(application, &context, Vec::new());
    assert!(taide_native_ui::editor_surface::is_tab_focus_mode(&context));
    focus_body(application, &context, view);
    paint(
        application,
        &context,
        key(egui::Key::Tab, egui::Modifiers::NONE),
    );
    paint(application, &context, Vec::new());
    assert_eq!(text(application, view), TEXT);
    focus_body(application, &context, view);
    paint(application, &context, key(egui::Key::M, CONTROL_SHIFT));
    paint(application, &context, Vec::new());
    assert!(!taide_native_ui::editor_surface::is_tab_focus_mode(
        &context
    ));
}

#[test]
fn 실제_app_tab_focus_모드의_tab은_원본처럼_ai_inline_제안을_수락하지_않는다() {
    let mut fixture = fixture_with_view_state(
        "--native-inlay-hints",
        false,
        |_, _, _| true,
        None,
        AI_PREFIX,
    );
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    {
        let mut settings = application.services.state.settings.write();
        settings.ai_auto_tab_enabled = true;
        settings.ai_provider = Some(taide_model::ai::AiProviderId::Omlx);
        settings.ai_model = Some(AI_MODEL.into());
    }
    let requests = Arc::new(Mutex::new(Vec::new()));
    let recorded = requests.clone();
    application.editor_state.editor_completion.inline =
        crate::editor_ai_completion::State::with_complete(Arc::new(move |_, request, _| {
            recorded.lock().unwrap().push(request.clone());
            Box::pin(async move {
                Ok(taide_model::ai::AiTextResponse {
                    request_id: request.request_id,
                    text: Some(AI_GENERATED.into()),
                })
            })
        }));
    focus_body(application, &context, view);
    paint(application, &context, key(egui::Key::End, COMMAND));
    paint(application, &context, vec![egui::Event::Text(";".into())]);
    let typed = format!("{AI_PREFIX};");
    wait(application, &context, "AI request", |application| {
        requests
            .lock()
            .unwrap()
            .last()
            .is_some_and(|request| request.prefix == typed)
            && text(application, view) == typed
    });
    let started = Instant::now();
    while !text_contains(&paint(application, &context, Vec::new()), AI_GENERATED) {
        assert!(
            started.elapsed() < SETTLE_DEADLINE,
            "AI ghost was not painted"
        );
        eframe::App::logic(application, &context, &mut eframe::Frame::_new_kittest());
        crate::idle_step::idle(&context);
    }
    taide_native_ui::editor_surface::toggle_tab_focus_mode(&context);
    paint(
        application,
        &context,
        key(egui::Key::Tab, egui::Modifiers::NONE),
    );
    paint(application, &context, Vec::new());
    assert_eq!(text(application, view), typed);
}

#[test]
fn 실제_app_paste_as_text와_paste_as는_주입_클립보드의_평문을_선택_위치에_붙인다() {
    let mut fixture = fixture_with_language(TEXT, "txt");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let clipboard = inject_clipboard(application, &context);
    *clipboard.text.lock().unwrap() = PASTED.into();
    for (command, expected) in [
        (PASTE_AS_TEXT, format!("{PASTED}{TEXT}")),
        (PASTE_AS, format!("{PASTED}{PASTED}{TEXT}")),
    ] {
        let end = text(application, view).find("let value").unwrap();
        select(application, view, end, end);
        focus_body(application, &context, view);
        run_palette(application, &context, command);
        wait(application, &context, command, |application| {
            text(application, view) == expected
        });
    }
    assert!(clipboard.plain.lock().unwrap().is_empty());
    assert!(clipboard.html.lock().unwrap().is_empty());
}

#[test]
fn 실제_app_구문_강조_복사는_주입_클립보드에_html과_평문을_함께_쓰고_평문_문서는_평문만_쓴다() {
    let mut fixture = fixture_with_language(TEXT, "rs");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let clipboard = inject_clipboard(application, &context);
    let keyword = first_token_color(application, &context, view);
    select(application, view, 0, VALUE_CARET);
    focus_body(application, &context, view);
    run_palette(application, &context, COPY_HIGHLIGHTED);
    wait(application, &context, "html copy", |_| {
        !clipboard.html.lock().unwrap().is_empty()
    });
    let (html, alternative) = clipboard.html.lock().unwrap()[0].clone();
    assert!(html.starts_with(HTML_PREFIX), "{html}");
    assert!(html.contains(HTML_WHITE_SPACE), "{html}");
    let span_colors = html
        .match_indices(SPAN_COLOR_PREFIX)
        .map(|(index, prefix)| {
            let start = index + prefix.len();
            &html[start..start + HEX_COLOR_LENGTH]
        })
        .collect::<BTreeSet<_>>();
    assert!(html.contains(KEYWORD_SPAN_END), "{html}");
    assert!(span_colors.contains(keyword.as_str()), "{keyword} {html}");
    assert!(span_colors.len() > 1, "{html}");
    assert_eq!(alternative, &TEXT[..VALUE_CARET]);
    assert!(clipboard.plain.lock().unwrap().is_empty());

    let mut plain = fixture_with_language(TEXT, "txt");
    let context = plain.context.clone();
    let path = plain.path.clone();
    let application = plain.application.as_mut().unwrap();
    let view = body_view(application, &path, &plain.tab);
    let clipboard = inject_clipboard(application, &context);
    select(application, view, 0, VALUE_CARET);
    focus_body(application, &context, view);
    run_palette(application, &context, COPY_HIGHLIGHTED);
    wait(application, &context, "plain copy", |_| {
        !clipboard.plain.lock().unwrap().is_empty()
    });
    assert_eq!(clipboard.plain.lock().unwrap()[0], &TEXT[..VALUE_CARET]);
    assert!(clipboard.html.lock().unwrap().is_empty());
}

#[test]
fn 실제_app_편집기_본문의_cmd_n은_같은_pane에_새_untitled_탭을_하나_열어_활성으로_두고_본문을_바꾸지_않는다()
 {
    let mut fixture = fixture_with_language(TEXT, "txt");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let project = fixture.project.clone();
    let source = fixture.tab.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &source);
    let existing = untitled_tabs(application, &project);
    let pane_of = |application: &NativeApplication, tab: &TabId| {
        let layout = application.controller.snapshot().layouts[&project].clone();
        taide_layout::service::find_tab(&layout.root, tab).map(|(pane, _)| pane.clone())
    };
    let pane = pane_of(application, &source).unwrap();
    focus_body(application, &context, view);
    paint(application, &context, key(egui::Key::N, COMMAND));
    wait(
        application,
        &context,
        "one untitled tab opens",
        |application| untitled_tabs(application, &project).len() == existing.len() + 1,
    );
    let opened = untitled_tabs(application, &project)
        .into_iter()
        .find(|tab| !existing.contains(tab))
        .unwrap();
    assert_eq!(pane_of(application, &opened), Some(pane.clone()));
    let layout = application.controller.snapshot().layouts[&project].clone();
    let Some(taide_model::layout::PaneNode::Leaf { active, .. }) =
        taide_layout::service::find_leaf(&layout.root, &pane)
    else {
        panic!("the source pane is gone");
    };
    assert_eq!(active.as_ref(), Some(&opened));
    assert_eq!(text(application, view), TEXT);
}

#[test]
fn 실제_app_키바인딩_편집기는_실행_경로_없는_명령행을_보이되_변경_기록을_막는다() {
    let mut fixture = fixture_with_language(TEXT, "txt");
    let context = fixture.context.clone();
    let application = fixture.application.as_mut().unwrap();
    let registry = crate::command_registry::registry().unwrap();
    for (id, is_editable) in [
        (GO_TO_LOCATION, false),
        (COPY_IME_DEBUG, false),
        (PERF_SNAPSHOT, false),
        (GOTO_LINE, true),
    ] {
        run_palette(application, &context, OPEN_KEYBINDINGS);
        paint(application, &context, Vec::new());
        assert!(application.commands_state.keybindings.is_open(), "{id}");
        paint(application, &context, Vec::new());
        paint(application, &context, vec![egui::Event::Text(id.into())]);
        let drawing = paint(application, &context, Vec::new());
        let label = registry.command(id).unwrap().label(&application.locale);
        let row = *text_centers(&drawing, &label)
            .first()
            .unwrap_or_else(|| panic!("{id} row is not listed"));
        let change_label = taide_native_ui::presentation::message(
            &application.locale,
            "settings.keymapChange",
            &[],
        );
        let change = text_centers(&drawing, &change_label)
            .into_iter()
            .min_by(|left, right| (left.y - row.y).abs().total_cmp(&(right.y - row.y).abs()))
            .unwrap();
        click(application, &context, change);
        paint(application, &context, Vec::new());
        assert_eq!(
            application.commands_state.keybindings.is_capturing(),
            is_editable,
            "{id}"
        );
        application.commands_state.keybindings.dismiss(&context);
        paint(application, &context, Vec::new());
    }
}

const PREVIEWED_LINES: usize = 200;
const PREVIEWED_LINE: usize = 150;
const HALF_LINE: f32 = 0.5;
const EXTRA_LINE_ABOVE: f32 = 1.0;
const CENTER_TOLERANCE: f32 = 1.0;

fn go_to_line(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
) -> Option<String> {
    focus_body(application, context, view);
    paint(application, context, key(egui::Key::G, CONTROL));
    paint(application, context, Vec::new());
    paint(application, context, Vec::new());
    application
        .commands_state
        .palette
        .inspection()
        .empty_message
        .clone()
}

fn ruler_marks(output: &egui::FullOutput) -> usize {
    let color = egui::Color32::from_rgba_unmultiplied(0, 122, 204, 153);
    output
        .shapes
        .iter()
        .filter(|clipped| matches!(&clipped.shape, egui::Shape::Rect(rect) if rect.fill == color))
        .count()
}

fn assert_is_centered(
    application: &NativeApplication,
    context: &egui::Context,
    view: ViewId,
    line: usize,
) {
    let body = crate::editor_context_menu::body(context, view).unwrap();
    let height = context.read_response(body).unwrap().rect.height();
    let line_height = application.editor.appearance.line_height;
    let center = (line as f32 - HALF_LINE - EXTRA_LINE_ABOVE / 2.0) * line_height;
    let expected = center - height / 2.0;
    let scroll = application.store.views().get(view).unwrap().scroll.y;
    assert!(
        (scroll - expected).abs() <= CENTER_TOLERANCE,
        "line {line}: scroll={scroll}, expected={expected}"
    );
}

#[test]
fn 실제_app_go_to_line은_원본처럼_숫자를_치는_동안_그_줄을_가운데에_보이고_취소하면_되돌린다() {
    let content = (1..=PREVIEWED_LINES)
        .map(|line| format!("line {line}\n"))
        .collect::<String>();
    let mut fixture = fixture_with_language(&content, "txt");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    select(application, view, 0, 0);
    let hint = go_to_line(application, &context, view);
    let lines = PREVIEWED_LINES + 1;
    assert_eq!(
        hint,
        Some(format!("Type a line number to go to (from 1 to {lines})."))
    );
    let before = application.store.views().get(view).unwrap().clone();
    for line in [PREVIEWED_LINE, PREVIEWED_LINE - 1] {
        paint(
            application,
            &context,
            key(egui::Key::A, egui::Modifiers::COMMAND),
        );
        paint(
            application,
            &context,
            vec![egui::Event::Text(format!(":{line}"))],
        );
        paint(application, &context, Vec::new());
        let output = paint(application, &context, Vec::new());
        assert_is_centered(application, &context, view, line);
        assert_eq!(ruler_marks(&output), 1);
        let current = application.store.views().get(view).unwrap();
        assert_eq!(current.selection, before.selection);
    }
    paint(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    paint(application, &context, Vec::new());
    paint(application, &context, Vec::new());
    let output = paint(application, &context, Vec::new());
    assert_eq!(ruler_marks(&output), 0);
    let current = application.store.views().get(view).unwrap();
    assert_eq!(current.scroll, before.scroll);
    assert_eq!(current.selection, before.selection);

    go_to_line(application, &context, view);
    paint(
        application,
        &context,
        vec![egui::Event::Text(PREVIEWED_LINE.to_string())],
    );
    paint(application, &context, Vec::new());
    paint(
        application,
        &context,
        key(egui::Key::Enter, egui::Modifiers::NONE),
    );
    paint(application, &context, Vec::new());
    paint(application, &context, Vec::new());
    assert_is_centered(application, &context, view, PREVIEWED_LINE);
    let current = application.store.views().get(view).unwrap();
    let head = current.selection.selections[0].head;
    let start = content.find(&format!("line {PREVIEWED_LINE}\n")).unwrap();
    assert_eq!(head, start);
}

#[test]
fn 실제_app_go_to_line은_원본처럼_저장하지_않은_새_문서에서도_그_줄로_간다() {
    const UNTITLED_TEXT: &str = "one\ntwo\nthree";
    let mut fixture = fixture_with_language(TEXT, "txt");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let project = fixture.project.clone();
    let source = fixture.tab.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &source);
    let existing = untitled_tabs(application, &project);
    focus_body(application, &context, view);
    paint(application, &context, key(egui::Key::N, COMMAND));
    let opened = |application: &NativeApplication| {
        let tab = untitled_tabs(application, &project)
            .into_iter()
            .find(|tab| !existing.contains(tab))?;
        let document = application.untitled.get(&tab)?.id;
        application
            .store
            .views()
            .for_document(document)
            .next()
            .map(|view| view.id)
    };
    let started = Instant::now();
    while opened(application).is_none() {
        assert!(started.elapsed() < SETTLE_DEADLINE);
        eframe::App::logic(application, &context, &mut eframe::Frame::_new_kittest());
        paint(application, &context, Vec::new());
        crate::idle_step::idle(&context);
    }
    let untitled = opened(application).unwrap();
    focus_body(application, &context, untitled);
    paint(
        application,
        &context,
        vec![egui::Event::Text(UNTITLED_TEXT.into())],
    );
    assert_eq!(text(application, untitled), UNTITLED_TEXT);
    let hint = go_to_line(application, &context, untitled);
    assert_eq!(
        hint.as_deref(),
        Some("Type a line number to go to (from 1 to 3).")
    );
    paint(application, &context, vec![egui::Event::Text("2".into())]);
    paint(application, &context, Vec::new());
    paint(
        application,
        &context,
        key(egui::Key::Enter, egui::Modifiers::NONE),
    );
    paint(application, &context, Vec::new());
    let current = application.store.views().get(untitled).unwrap();
    assert_eq!(
        current.selection.selections[0].head,
        UNTITLED_TEXT.find("two").unwrap()
    );
}
