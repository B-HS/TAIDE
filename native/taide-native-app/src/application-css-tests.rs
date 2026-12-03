use super::super::inlay_hints_tests::{body_view, fixture_with_language, paint, wait};
use super::super::selection_ranges_tests::run_palette;
use super::*;
use taide_native_editor::css_format;
use taide_native_editor::diagnostics::Severity;
use taide_native_editor::folding::FoldRegion;
use taide_native_editor::view::{Selection, SelectionSet};

const CSS: &str =
    ".a {\n  color:red;\n  margin:0;\n}\n/* #region x */\n.b{top:0}\n/* #endregion */\n";
const SCSS: &str = "// #region\n.a {\n  &:hover { b: c; }\n}\n// #endregion\n";
const PASTED: &str = ".x{y:z}";
const SAVED: &str = ".s{t:u}";
const MAX_SAVE_UNDOS: usize = 4;
const LIMITS: css_format::Limits = css_format::Limits {
    max_bytes: 1 << 20,
    max_output_bytes: 1 << 20,
    max_indent_width: 1024,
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
    let edits = css_format::format(
        input,
        range,
        css_format::Options {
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

fn wait_folds(
    application: &mut NativeApplication,
    context: &egui::Context,
    document: DocumentId,
    regions: &[(usize, usize, Option<&str>)],
) {
    wait(application, context, "built-in css folds", |application| {
        let snapshot = application.store.documents().snapshot(document).unwrap();
        application
            .editor_state
            .editor_folding
            .builtin_model(&snapshot)
            .is_some_and(|model| {
                model.regions().len() == regions.len()
                    && regions.iter().all(|&(start_line, end_line, kind)| {
                        model.regions().contains(&FoldRegion {
                            start_line,
                            end_line,
                        }) && model.kind(start_line) == kind
                    })
            })
    });
    let snapshot = application.store.documents().snapshot(document).unwrap();
    assert!(
        application
            .editor_state
            .editor_symbols
            .builtin_model(&snapshot)
            .is_some()
    );
}

#[test]
fn actual_app의_css는_외부서버없이_접기와_문서_선택_붙여넣기_저장_포맷을_공급한다() {
    let mut fixture = fixture_with_language(CSS, "css");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    assert_eq!(
        application
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .metadata
            .language_id,
        "css"
    );
    wait_folds(
        application,
        &context,
        document,
        &[(0, 2, None), (4, 6, Some("region"))],
    );
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    run_palette(application, &context, "monaco.editor.action.formatDocument");
    let formatted = expected(application, document, CSS, None);
    assert!(formatted.contains("color: red;") && formatted.contains("}\n\n/* #region x */"));
    wait(application, &context, "document format", |application| {
        text(application, document) == formatted
    });
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), CSS);
    let start = CSS.find("color").unwrap();
    let end = start + "color:red;".len();
    select(application, view, start..end);
    paint(application, &context, Vec::new());
    context.memory_mut(|memory| memory.request_focus(body));
    run_palette(
        application,
        &context,
        "monaco.editor.action.formatSelection",
    );
    let selection = expected(application, document, CSS, Some(start..end));
    assert!(selection.contains("color: red;\n  margin:0;"));
    wait(application, &context, "selection format", |application| {
        text(application, document) == selection
    });
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), CSS);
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
    select(application, view, 0..CSS.len());
    paint(application, &context, Vec::new());
    context.memory_mut(|memory| memory.request_focus(body));
    paint(
        application,
        &context,
        vec![egui::Event::Paste(PASTED.into())],
    );
    let pasted = expected(application, document, PASTED, Some(0..PASTED.len()));
    assert!(pasted.starts_with(".x {\n") && pasted.ends_with("y: z\n}"));
    wait(application, &context, "paste format", |application| {
        text(application, document) == pasted
    });
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), PASTED);
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), CSS);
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
    let snapshot = application.store.save_snapshot(document).unwrap();
    assert!(
        application.submit(HostCommand::Editor(crate::domains::editor::Command::Save {
            path: path.clone(),
            snapshot,
        }))
    );
    wait(application, &context, "save format", |application| {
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

#[test]
fn actual_app의_scss는_한줄주석_region과_중첩규칙_접기를_공급하고_문서포맷을_적용한다() {
    let mut fixture = fixture_with_language(SCSS, "scss");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    wait_folds(
        application,
        &context,
        document,
        &[(0, 4, Some("region")), (1, 2, None)],
    );
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    run_palette(application, &context, "monaco.editor.action.formatDocument");
    let formatted = expected(application, document, SCSS, None);
    assert!(formatted.contains("&:hover {\n"));
    wait(
        application,
        &context,
        "scss document format",
        |application| text(application, document) == formatted,
    );
}

fn builtin_symbols(
    application: &mut NativeApplication,
    context: &egui::Context,
    document: DocumentId,
) -> Vec<(
    String,
    taide_native_editor::document_symbols::SymbolKind,
    std::ops::Range<usize>,
)> {
    wait(
        application,
        context,
        "built-in css symbols",
        |application| {
            let snapshot = application.store.documents().snapshot(document).unwrap();
            application
                .editor_state
                .editor_symbols
                .builtin_model(&snapshot)
                .is_some()
        },
    );
    let snapshot = application.store.documents().snapshot(document).unwrap();
    application
        .editor_state
        .editor_symbols
        .builtin_model(&snapshot)
        .unwrap()
        .symbols()
        .iter()
        .map(|symbol| (symbol.name.clone(), symbol.kind, symbol.bytes.clone()))
        .collect()
}

#[test]
fn actual_app의_css는_외부서버없이_규칙과_media_심볼로_고정줄을_공급한다() {
    use taide_native_editor::document_symbols::SymbolKind;
    const ROWS: usize = 60;
    const SCROLL_LINE: usize = 20;
    let rule = format!(".box, .wide {{\n{}}}\n", "  color: red;\n".repeat(ROWS));
    let media = "@media screen { a { b: c } }\n";
    let source = format!("{rule}{media}");
    let mut fixture = fixture_with_language(&source, "css");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    let rule_end = rule.len() - 1;
    let media_start = rule.len();
    let nested = media_start + media.find("a {").unwrap();
    assert_eq!(
        builtin_symbols(application, &context, document),
        [
            (".box".to_owned(), SymbolKind::CLASS, 0..rule_end),
            (
                ".wide".to_owned(),
                SymbolKind::CLASS,
                ".box, ".len()..rule_end
            ),
            (
                "@media screen".to_owned(),
                SymbolKind::MODULE,
                media_start..source.len() - 1
            ),
            (
                "a".to_owned(),
                SymbolKind::CLASS,
                nested..nested + "a { b: c }".len()
            ),
        ]
    );
    let snapshot = application.store.documents().snapshot(document).unwrap();
    assert!(
        application
            .editor_state
            .editor_symbols
            .builtin_model(&snapshot)
            .unwrap()
            .sticky_model()
            .is_some()
    );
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
        "CSS rule scope must stay pinned while its declarations are scrolled"
    );
}

#[test]
fn actual_app의_scss는_변수_mixin_function_심볼을_공급한다() {
    use taide_native_editor::document_symbols::SymbolKind;
    let variable = "$gap: 4px;";
    let mixin = "@mixin pad($x) { padding: $x; }";
    let function = "@function twice($n) { @return $n * 2; }";
    let source = format!("{variable}\n{mixin}\n{function}\n");
    let mut fixture = fixture_with_language(&source, "scss");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    let mixin_start = variable.len() + 1;
    let function_start = mixin_start + mixin.len() + 1;
    assert_eq!(
        builtin_symbols(application, &context, document),
        [
            (
                "$gap".to_owned(),
                SymbolKind::VARIABLE,
                0..variable.len() - 1
            ),
            (
                "pad".to_owned(),
                SymbolKind::METHOD,
                mixin_start..mixin_start + mixin.len()
            ),
            (
                "twice".to_owned(),
                SymbolKind::FUNCTION,
                function_start..function_start + function.len()
            ),
        ]
    );
}

#[test]
fn actual_app의_css는_스마트선택으로_값에서_선언과_규칙까지_확장하고_되돌린다() {
    let source = "a { color: red; }\n";
    let mut fixture = fixture_with_language(source, "css");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let declaration = source.find("color").unwrap()..source.find(';').unwrap();
    let rule = 0..source.find('}').unwrap() + 1;
    let caret = source.find("ed").unwrap();
    select(application, view, caret..caret);
    paint(application, &context, Vec::new());
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    let mut expansions = 0;
    let mut reached_declaration = false;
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
        wait(application, &context, "css smart select", |application| {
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
        let selected = selected.anchor.min(selected.head)..selected.anchor.max(selected.head);
        reached_declaration |= selected == declaration;
        if selected == rule {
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
    assert!(reached_declaration);
    assert_eq!(
        selected.anchor.min(selected.head)..selected.anchor.max(selected.head),
        rule
    );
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
        wait(application, &context, "css smart shrink", |application| {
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

fn focus_body(application: &mut NativeApplication, context: &egui::Context, view: ViewId) {
    paint(application, context, Vec::new());
    let body = crate::editor_context_menu::body(context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
}

#[test]
fn actual_app의_scss는_외부서버없이_스코프를_구분한_변수_하이라이트와_쓰기_종류를_공급한다() {
    let source = "$a: 1; .x { $a: 2; width: $a; } .y { width: $a }\n";
    let mut fixture = fixture_with_language(source, "scss");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let usage = source.rfind("$a").unwrap();
    select(application, view, usage + 1..usage + 1);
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
        "scss built-in highlights",
        |application| display(application).is_some_and(|display| !display.layer.items().is_empty()),
    );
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
        [0..2, usage..usage + 2]
    );
    assert_ne!(inline[0].1, inline[1].1);
}

fn problem_codes(
    application: &NativeApplication,
) -> Vec<(String, Severity, std::ops::Range<usize>)> {
    application
        .editor_state
        .lsp_diagnostics
        .problems(&application.store)
        .into_iter()
        .map(|problem| {
            let message = &problem.marker.message;
            assert_eq!(message.source.as_deref(), Some("css"));
            (
                message.code.clone().unwrap_or_default(),
                message.severity,
                problem.marker.bytes.clone(),
            )
        })
        .collect()
}

#[test]
fn actual_app의_css는_파서오류와_기본_lint를_문제와_밑줄로_게시하고_편집뒤_재검사한다() {
    let source = "a { }\nb { colr: red; }\n@font-face { font-family: x }\nc { color: red\n";
    let mut fixture = fixture_with_language(source, "css");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    wait(
        application,
        &context,
        "css built-in diagnostics",
        |application| problem_codes(application).len() == 4,
    );
    let unknown = source.find("colr").unwrap();
    let font_face = source.find("@font-face").unwrap();
    let problems = problem_codes(application);
    assert_eq!(
        problems[..3],
        [
            ("emptyRules".to_owned(), Severity::Warning, 0..1),
            (
                "unknownProperties".to_owned(),
                Severity::Warning,
                unknown..unknown + 4
            ),
            (
                "fontFaceProperties".to_owned(),
                Severity::Warning,
                font_face..font_face + "@font-face { font-family: x }".len()
            ),
        ]
    );
    assert_eq!(
        (problems[3].0.as_str(), problems[3].1),
        ("css-semicolonexpected", Severity::Error)
    );
    let snapshot = application.store.documents().snapshot(document).unwrap();
    assert_eq!(
        application
            .editor_state
            .lsp_diagnostics
            .display(&application.store, &snapshot)
            .unwrap()
            .markers()
            .len(),
        4
    );
    select(application, view, unknown..unknown + 4);
    focus_body(application, &context, view);
    paint(
        application,
        &context,
        vec![egui::Event::Text("color".into())],
    );
    wait(
        application,
        &context,
        "css diagnostics after edit",
        |application| {
            problem_codes(application)
                .iter()
                .map(|(code, _, _)| code.as_str())
                .eq(["emptyRules", "fontFaceProperties", "css-semicolonexpected"])
        },
    );
}

#[test]
fn actual_app의_scss는_외부서버없이_정의로_이동하고_참조를_peek에_모은다() {
    use taide_native_editor::symbol_locations::{Command, Kind, Mode};
    let source = "$gap: 1; .a { margin: $gap; } .b { padding: $gap; }\n";
    let mut fixture = fixture_with_language(source, "scss");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let usage = source.rfind("$gap").unwrap();
    select(application, view, usage + 1..usage + 1);
    focus_body(application, &context, view);
    let request = |application: &mut NativeApplication, kind, mode| {
        application.editor_state.document_edits.push((
            fixture.tab.clone(),
            DocumentEdit::Location(Command::Request { kind, mode }),
        ));
    };
    request(application, Kind::Definition, Mode::GoTo);
    wait(
        application,
        &context,
        "scss built-in definition",
        |application| {
            let selected = application
                .store
                .views()
                .get(view)
                .unwrap()
                .selection
                .selections[0];
            (selected.anchor, selected.head) == (0, 0)
        },
    );
    select(application, view, usage + 1..usage + 1);
    request(application, Kind::References, Mode::Peek);
    wait(
        application,
        &context,
        "scss built-in references",
        |application| {
            application
                .editor_state
                .editor_locations
                .current(view)
                .and_then(|session| session.model.as_ref())
                .is_some_and(|model| model.targets().len() == 3)
        },
    );
    let model = application
        .editor_state
        .editor_locations
        .current(view)
        .and_then(|session| session.model.clone())
        .unwrap();
    let snapshot = application
        .store
        .documents()
        .snapshot(application.store.views().get(view).unwrap().document)
        .unwrap();
    let starts = model
        .targets()
        .iter()
        .map(|target| {
            taide_native_editor::lsp::position_to_byte(&snapshot, target.range.start).unwrap()
        })
        .collect::<Vec<_>>();
    assert_eq!(starts, [0, source.find("$gap;").unwrap(), usage]);
}

#[test]
fn actual_app의_scss는_외부서버없이_f2로_같은_스코프_변수만_바꾸고_undo_한번에_되돌린다() {
    let source = "$gap: 1; .a { $gap: 2; margin: $gap; } .b { padding: $gap; }\n";
    let renamed = "$space: 1; .a { $gap: 2; margin: $gap; } .b { padding: $space; }\n";
    let mut fixture = fixture_with_language(source, "scss");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    let usage = source.rfind("$gap").unwrap();
    select(application, view, usage + 1..usage + 1);
    focus_body(application, &context, view);
    paint(
        application,
        &context,
        super::super::inlay_hints_tests::key(egui::Key::F2, egui::Modifiers::NONE),
    );
    wait(
        application,
        &context,
        "scss built-in rename prepared",
        |application| {
            application
                .editor_state
                .editor_rename
                .state
                .prepared()
                .is_some_and(|(_, prepared)| prepared.name == "$gap")
        },
    );
    paint(application, &context, Vec::new());
    let mut events = vec![egui::Event::Text("$space".into())];
    events.extend(super::super::inlay_hints_tests::key(
        egui::Key::Enter,
        egui::Modifiers::NONE,
    ));
    paint(application, &context, events);
    wait(
        application,
        &context,
        "scss built-in rename applied",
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

fn candidate_labels(application: &NativeApplication, view: ViewId) -> Vec<String> {
    application
        .editor_state
        .editor_completion
        .candidates(&application.store, view)
        .map(|items| items.iter().map(|item| item.item.label.clone()).collect())
        .unwrap_or_default()
}

#[test]
fn actual_app의_css는_외부서버없이_속성_완성을_공급하고_수락뒤_값_완성을_다시연다() {
    let source = ".a{colo}";
    let accepted = ".a{color: ;}";
    let mut fixture = fixture_with_language(source, "css");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    let snapshot = application.store.documents().snapshot(document).unwrap();
    assert!(crate::editor_completion::css::applies(&snapshot));
    assert_eq!(
        crate::editor_completion::css::triggers(&snapshot),
        ["/", "-", ":"]
    );
    let word_end = source.len() - 1;
    select(application, view, word_end..word_end);
    focus_body(application, &context, view);
    application.editor_state.document_edits.push((
        fixture.tab.clone(),
        DocumentEdit::Completion(taide_native_editor::completion::Command::Trigger),
    ));
    paint(application, &context, Vec::new());
    wait(
        application,
        &context,
        "css property candidate",
        |application| candidate_labels(application, view).contains(&"color".to_owned()),
    );
    let groups = application
        .editor_state
        .editor_completion
        .groups(&application.store, view)
        .unwrap();
    assert!(
        groups
            .values()
            .any(|group| group.provider == crate::editor_css::provider())
    );
    let color = application
        .editor_state
        .editor_completion
        .candidates(&application.store, view)
        .unwrap()
        .into_iter()
        .find(|candidate| candidate.item.label == "color")
        .cloned()
        .unwrap();
    assert_eq!(color.text(), "color: $0;");
    assert!(color.is_snippet());
    assert_eq!(color.replace, 3..word_end);
    assert_eq!(
        color.item.kind,
        Some(taide_native_editor::completion::CompletionItemKind::PROPERTY)
    );
    paint(application, &context, Vec::new());
    paint(
        application,
        &context,
        super::super::inlay_hints_tests::key(egui::Key::Tab, egui::Modifiers::NONE),
    );
    assert_eq!(text(application, document), accepted);
    let cursor = accepted.find(';').unwrap();
    assert_eq!(
        application
            .store
            .views()
            .get(view)
            .unwrap()
            .selection
            .selections,
        [Selection {
            anchor: cursor,
            head: cursor
        }]
    );
    wait(
        application,
        &context,
        "css value retrigger",
        |application| candidate_labels(application, view).contains(&"red".to_owned()),
    );
    let red = application
        .editor_state
        .editor_completion
        .candidates(&application.store, view)
        .unwrap()
        .into_iter()
        .find(|candidate| candidate.item.label == "red")
        .cloned()
        .unwrap();
    assert_eq!(
        red.item.kind,
        Some(taide_native_editor::completion::CompletionItemKind::COLOR)
    );
    assert!(!red.is_snippet());
    assert_eq!(std::fs::read_to_string(&path).unwrap(), source);
    paint(
        application,
        &context,
        super::super::inlay_hints_tests::key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), source);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn actual_app의_scss는_외부서버없이_선택자_명시도와_속성_설명_hover를_공급한다() {
    let source = ".a { &:hover { color: red; } }\n";
    let mut fixture = fixture_with_language(source, "scss");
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
        std::collections::HashSet::from([crate::editor_css::provider()])
    );
    let selector = source.find("&:hover").unwrap();
    super::show_json_hover(
        application,
        &context,
        &fixture.tab,
        view,
        selector + "&:ho".len(),
        "scss selector hover",
    );
    let selector_text = selector..selector + "&:hover".len();
    assert_eq!(
        super::json_hover_ranges(application, view),
        Some(vec![selector_text])
    );
    let output = paint(application, &context, Vec::new());
    assert!(super::super::inlay_hints_tests::text_contains(
        &output,
        "<element class=\"a\" :hover>"
    ));
    assert!(super::super::inlay_hints_tests::text_contains(
        &output,
        "Selector Specificity"
    ));
    assert!(super::super::inlay_hints_tests::text_contains(
        &output,
        "(0, 1, 0)"
    ));
    let declaration = source.find("color").unwrap();
    super::show_json_hover(
        application,
        &context,
        &fixture.tab,
        view,
        declaration + 1,
        "scss property hover",
    );
    let declaration_text = declaration..declaration + "color: red".len();
    assert_eq!(
        super::json_hover_ranges(application, view),
        Some(vec![declaration_text])
    );
    let output = paint(application, &context, Vec::new());
    assert!(super::super::inlay_hints_tests::text_contains(
        &output,
        "Sets the color of an element's text"
    ));
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn actual_app의_css_내장_완성_hover는_readonly_large_untitled_조건을_따른다() {
    let source = ".a{color:red}\n.b{marg}\n";
    let declaration = source.find("color").unwrap();
    super::assert_builtin_readonly_large_and_untitled(super::BuiltinCase {
        language: "css",
        source,
        hover: declaration..declaration + "color:red".len(),
        completion: source.find(".b{marg").unwrap() + ".b{marg".len(),
        candidate: "margin",
        provider: crate::editor_css::provider(),
        applies: crate::editor_completion::css::applies,
    });
}

#[test]
fn actual_app의_css는_입력_포맷_공급자가_없어_닫는_중괄호_입력을_포맷하지_않는다() {
    let source = ".a{color:red";
    let typed = ".a{color:red}";
    let mut fixture = fixture_with_language(source, "css");
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    let on_type = {
        let mut settings = application.services.state.settings.write();
        let on_type = settings.editor_format_on_type;
        settings.editor_format_on_type = true;
        on_type
    };
    select(application, view, source.len()..source.len());
    focus_body(application, &context, view);
    paint(application, &context, vec![egui::Event::Text("}".into())]);
    assert_eq!(text(application, document), typed);
    assert!(
        !application
            .editor_state
            .editor_formatting
            .is_requested(view)
    );
    let formatted = expected(application, document, typed, None);
    assert_ne!(formatted, typed);
    let snapshot = application.store.documents().snapshot(document).unwrap();
    assert!(crate::editor_formatting::is_native_eligible(&snapshot));
    let typed_input = taide_native_ui::editor_formatting_input::Kind::Type {
        character: '}',
        position: taide_native_editor::lsp::byte_to_position(&snapshot, typed.len()).unwrap(),
    };
    let providers = application
        .editor_state
        .lsp
        .as_ref()
        .map(|lsp| lsp.automatic_formatting_providers(&fixture.project, &snapshot, &typed_input))
        .unwrap_or_default();
    assert!(providers.is_empty());
    let input = |kind| {
        HostCommand::Editor(crate::domains::editor::Command::FormatEditorInput {
            project: fixture.project.clone(),
            source: view,
            owner: view,
            input: taide_native_ui::editor_formatting_input::Input {
                document,
                revision: snapshot.revision,
                kind,
            },
        })
    };
    assert!(!application.submit(input(typed_input)));
    assert!(
        !application
            .editor_state
            .editor_formatting
            .is_requested(view)
    );
    paint(application, &context, Vec::new());
    assert_eq!(text(application, document), typed);
    assert!(
        application.failure_log.logged.is_empty(),
        "{:?}",
        application.failure_log.logged
    );
    let paste = {
        let mut settings = application.services.state.settings.write();
        let paste = settings.editor_format_on_paste;
        settings.editor_format_on_paste = true;
        paste
    };
    let pasted = expected(application, document, typed, Some(0..typed.len()));
    assert_ne!(pasted, typed);
    let whole = taide_native_editor::lsp::LspRange {
        start: taide_native_editor::lsp::Position::default(),
        end: taide_native_editor::lsp::byte_to_position(&snapshot, typed.len()).unwrap(),
    };
    assert!(application.submit(input(
        taide_native_ui::editor_formatting_input::Kind::Paste { range: whole }
    )));
    assert!(
        application
            .editor_state
            .editor_formatting
            .is_requested(view)
    );
    wait(application, &context, "CSS paste control", |application| {
        !application
            .editor_state
            .editor_formatting
            .is_requested(view)
    });
    assert_eq!(text(application, document), pasted);
    {
        let mut settings = application.services.state.settings.write();
        settings.editor_format_on_type = on_type;
        settings.editor_format_on_paste = paste;
    }
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}
