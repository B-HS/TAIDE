use super::*;
use crate::application::inlay_hints_tests::{
    body_view, fixture_with_language_and_setup, key, paint, quiesce_file_observations,
    text_contains, wait,
};
use crate::editor_typescript::tests::exclusive_engine_test;
use std::os::unix::fs::PermissionsExt;
use std::path::{Path, PathBuf};
use taide_native_editor::diagnostics::Severity;
use taide_native_editor::document_symbols::SymbolKind;
use taide_native_editor::view::{Selection, SelectionSet};

const BROKEN: &str = "class Kept {\n    method() {}\n}\nconst x = ;\n";
const JAVASCRIPT: &str = "function f(a: number) {}\n";
const TYPESCRIPT_REACT: &str = "export class View {}\n";
const IF_ROWS: usize = 60;
const SCROLL_LINE: usize = 20;
const EXECUTABLE_MODE: u32 = 0o700;
const MOCK_MODE: &str = "--native-inlay-hints";

type Problem = (
    String,
    Option<String>,
    Option<String>,
    Severity,
    std::ops::Range<usize>,
);

fn fixture_directory(path: &str) -> PathBuf {
    Path::new(path)
        .parent()
        .and_then(Path::parent)
        .unwrap()
        .to_path_buf()
}

fn reconnect(application: &mut NativeApplication, path_var: &Path) {
    let lsp = application.editor_state.lsp.take().unwrap();
    application
        .runtime
        .handle()
        .clone()
        .block_on(lsp.disconnect())
        .unwrap();
    application.editor_state.lsp = Some(
        crate::lsp::LspBridge::connect(
            application.services.clone(),
            path_var.as_os_str().to_owned(),
            Arc::new(|| {}),
        )
        .unwrap(),
    );
}

fn isolate(application: &mut NativeApplication, path: &str, _: &ProjectId, _: &TabId) {
    reconnect(application, &fixture_directory(path).join("bin"));
}

fn problems(application: &NativeApplication) -> Vec<Problem> {
    application
        .editor_state
        .lsp_diagnostics
        .problems(&application.store)
        .into_iter()
        .map(|problem| {
            let message = &problem.marker.message;
            (
                message.text.clone(),
                message.code.clone(),
                message.source.clone(),
                message.severity,
                problem.marker.bytes.clone(),
            )
        })
        .collect()
}

fn has_builtin_symbols(application: &NativeApplication, document: DocumentId) -> bool {
    let snapshot = application.store.documents().snapshot(document).unwrap();
    application
        .editor_state
        .editor_symbols
        .builtin_model(&snapshot)
        .is_some()
}

fn text(application: &NativeApplication, document: DocumentId) -> String {
    application
        .store
        .documents()
        .snapshot(document)
        .unwrap()
        .rope
        .to_string()
}

#[test]
fn 실제_app_ts_파일은_외부서버없이_syntax_진단을_문제와_밑줄로_게시하고_고치면_지운다() {
    let _turn = exclusive_engine_test();
    let mut fixture = fixture_with_language_and_setup(BROKEN, "ts", isolate);
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    wait(
        application,
        &context,
        "typescript syntax diagnostics",
        |application| !problems(application).is_empty(),
    );
    let semicolon = BROKEN.find(" ;").unwrap() + 1;
    assert_eq!(
        problems(application),
        [(
            "Expression expected.".to_owned(),
            Some("1109".to_owned()),
            None,
            Severity::Error,
            semicolon..semicolon + 1
        )]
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
        1
    );
    let state = application.store.views().get(view).unwrap().clone();
    application
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: semicolon,
                    head: semicolon,
                }],
            },
            state.scroll,
            state.folds,
        )
        .unwrap();
    paint(application, &context, Vec::new());
    let body = crate::editor_context_menu::body(&context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
    paint(application, &context, vec![egui::Event::Text("1".into())]);
    wait(
        application,
        &context,
        "typescript diagnostics after edit",
        |application| {
            text(application, document).contains("const x = 1;") && problems(application).is_empty()
        },
    );
    assert!(has_builtin_symbols(application, document));
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
    assert!(
        application
            .editor_state
            .typescript
            .symbol_documents()
            .is_empty()
    );
}

#[test]
fn 실제_app_ts_파일은_외부서버없이_navigation_tree_심볼로_outline과_고정줄을_공급한다() {
    let _turn = exclusive_engine_test();
    let statements = "            flag = !flag;\n".repeat(IF_ROWS);
    let source = format!(
        "export class Service {{\n    run(flag: boolean) {{\n        if (flag) {{\n{statements}        }}\n    }}\n}}\n"
    );
    let mut fixture = fixture_with_language_and_setup(&source, "ts", isolate);
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let project = fixture.project.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    wait(
        application,
        &context,
        "typescript navigation tree symbols",
        |application| has_builtin_symbols(application, document),
    );
    let snapshot = application.store.documents().snapshot(document).unwrap();
    let model = application
        .editor_state
        .editor_symbols
        .builtin_model(&snapshot)
        .unwrap()
        .clone();
    let run = source.find("run(").unwrap();
    let run_end = source.rfind("    }\n}").unwrap() + "    }".len();
    assert_eq!(
        model
            .symbols()
            .iter()
            .map(|symbol| (
                symbol.name.as_str(),
                symbol.kind,
                symbol.container_label.as_str(),
                symbol.bytes.clone(),
                symbol.selection.clone()
            ))
            .collect::<Vec<_>>(),
        [
            (
                "Service",
                SymbolKind::CLASS,
                "",
                0..source.len() - 1,
                0..source.len() - 1
            ),
            (
                "run",
                SymbolKind::METHOD,
                "Service",
                run..run_end,
                run..run_end
            ),
        ]
    );
    assert!(
        application
            .editor_state
            .editor_symbols
            .model(&project, &snapshot)
            .is_some_and(|outline| Arc::ptr_eq(outline, &model))
    );
    assert_eq!(
        application
            .editor_state
            .editor_symbols
            .palette(Some(&project), Some(&snapshot))
            .entries
            .map(|entries| entries.len()),
        Some(2)
    );
    assert!(
        application
            .editor_state
            .editor_symbols
            .sticky(&project, &snapshot)
            .is_some_and(|sticky| Arc::ptr_eq(&sticky, model.sticky_model().unwrap()))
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
    let sticky_lines = (0..3usize)
        .map(|index| {
            context
                .read_response(body.with(("sticky-line", index)))
                .is_some()
        })
        .collect::<Vec<_>>();
    assert_eq!(
        sticky_lines,
        [true, true, false],
        "class and method stay pinned from the symbols, the if block is no symbol"
    );
}

#[test]
fn 실제_app_js_파일은_javascript_서비스의_문법으로_진단하고_tsx는_내장_공급을_받지_않는다() {
    let _turn = exclusive_engine_test();
    let mut fixture = fixture_with_language_and_setup(JAVASCRIPT, "js", isolate);
    let context = fixture.context.clone();
    let application = fixture.application.as_mut().unwrap();
    wait(
        application,
        &context,
        "javascript syntax diagnostics",
        |application| !problems(application).is_empty(),
    );
    let annotation = JAVASCRIPT.find("number").unwrap();
    assert_eq!(
        problems(application),
        [(
            "Type annotations can only be used in TypeScript files.".to_owned(),
            Some("8010".to_owned()),
            None,
            Severity::Error,
            annotation..annotation + "number".len()
        )]
    );
    drop(fixture);

    let mut fixture = fixture_with_language_and_setup(TYPESCRIPT_REACT, "tsx", isolate);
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
        "typescriptreact"
    );
    eframe::App::logic(application, &context, &mut eframe::Frame::_new_kittest());
    assert!(
        application
            .editor_state
            .typescript
            .symbol_documents()
            .is_empty()
    );
    assert!(!has_builtin_symbols(application, document));
    assert!(problems(application).is_empty());
}

const NAVIGATION: &str = "class Point {\n    constructor(public x: number, public y: number) {}\n    /** Scales the point. */\n    scale(by: number): Point { return new Point(this.x * by, this.y * by); }\n}\nlet total = 1;\ntotal = total + 1;\nconst anchor = new Point(1, 2);\nanchor";
const PEEK: &str = "function helper(value: number) { return value * 2; }\nconst result = helper(1) + helper(2);\nresult.toFix";
const SCALE_DETAIL: &str = "(method) Point.scale(by: number): Point";
const SCALE_DOCUMENTATION: &str = "Scales the point.";

fn place_cursor(application: &mut NativeApplication, view: ViewId, byte: usize) {
    let state = application.store.views().get(view).unwrap().clone();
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
            state.scroll,
            state.folds,
        )
        .unwrap();
}

fn focus(application: &mut NativeApplication, context: &egui::Context, view: ViewId) {
    paint(application, context, Vec::new());
    let body = crate::editor_context_menu::body(context, view).unwrap();
    context.memory_mut(|memory| memory.request_focus(body));
}

fn snapshot(
    application: &NativeApplication,
    view: ViewId,
) -> taide_native_editor::document::DocumentSnapshot {
    let document = application.store.views().get(view).unwrap().document;
    application.store.documents().snapshot(document).unwrap()
}

fn serves(
    application: &NativeApplication,
    snapshot: &taide_native_editor::document::DocumentSnapshot,
) -> bool {
    application
        .editor_state
        .lsp
        .as_ref()
        .is_some_and(|lsp| lsp.typescript(snapshot).is_some())
}

fn hover_providers(
    application: &NativeApplication,
    project: &ProjectId,
    snapshot: &taide_native_editor::document::DocumentSnapshot,
) -> HashSet<crate::editor_symbols::ProviderIdentity> {
    crate::editor_documentation::providers(
        application.editor_state.lsp.as_ref(),
        project,
        snapshot,
        crate::editor_documentation::Kind::Hover,
    )
}

fn labels(application: &NativeApplication, view: ViewId) -> Vec<String> {
    application
        .editor_state
        .editor_completion
        .candidates(&application.store, view)
        .map(|items| items.iter().map(|item| item.item.label.clone()).collect())
        .unwrap_or_default()
}

fn has_typescript_group(application: &NativeApplication, view: ViewId) -> bool {
    application
        .editor_state
        .editor_completion
        .groups(&application.store, view)
        .is_some_and(|groups| {
            groups
                .values()
                .any(|group| group.provider == crate::editor_typescript::provider())
        })
}

fn trigger_completion(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
    label: &str,
    phase: &str,
) {
    focus(application, context, view);
    application
        .editor_state
        .editor_completion
        .queue_command(view, taide_native_editor::completion::Command::Trigger);
    wait(application, context, phase, |application| {
        has_typescript_group(application, view)
            && labels(application, view).iter().any(|item| item == label)
    });
}

fn hover(
    application: &mut NativeApplication,
    context: &egui::Context,
    tab: &TabId,
    view: ViewId,
    byte: usize,
    phase: &str,
) -> Vec<std::ops::Range<usize>> {
    place_cursor(application, view, byte);
    application.editor_state.document_edits.push((
        tab.clone(),
        DocumentEdit::Documentation(taide_native_editor::documentation::Command::ShowHover),
    ));
    focus(application, context, view);
    let ranges = |application: &NativeApplication| {
        let request = application.editor_state.editor_documentation.request(
            &application.store,
            view,
            crate::editor_documentation::Kind::Hover,
        )?;
        let Some(crate::editor_documentation::Payload::Hover(parts)) =
            application.editor_state.editor_documentation.payload(
                &application.store,
                view,
                crate::editor_documentation::Kind::Hover,
            )
        else {
            return None;
        };
        parts
            .iter()
            .map(|part| {
                taide_native_editor::lsp::range_to_bytes(&request.snapshot, part.range).ok()
            })
            .collect::<Option<Vec<_>>>()
    };
    wait(application, context, phase, |application| {
        !application.editor_state.editor_documentation.pending(
            &application.store,
            view,
            crate::editor_documentation::Kind::Hover,
        ) && ranges(application).is_some_and(|ranges| !ranges.is_empty())
    });
    ranges(application).unwrap()
}

#[test]
fn 실제_app_ts_파일은_외부서버없이_완성_세부_hover_signature_하이라이트를_공급한다() {
    let _turn = exclusive_engine_test();
    let mut fixture = fixture_with_language_and_setup(NAVIGATION, "ts", isolate);
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let tab = fixture.tab.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &tab);
    let document = application.store.views().get(view).unwrap().document;
    wait(
        application,
        &context,
        "typescript service client",
        |application| serves(application, &snapshot(application, view)),
    );
    assert_eq!(
        hover_providers(application, &fixture.project, &snapshot(application, view)),
        HashSet::from([crate::editor_typescript::provider()])
    );

    let total = NAVIGATION.find("total").unwrap();
    place_cursor(application, view, total + 1);
    focus(application, &context, view);
    let highlights = |application: &NativeApplication| {
        application
            .editor_state
            .editor_highlights
            .display(
                &application.store,
                egui::ViewportId::ROOT,
                view,
                application.editor_state.editor_highlight_colors,
            )
            .map(|display| {
                display
                    .layer
                    .items()
                    .iter()
                    .filter_map(|item| match item.kind {
                        taide_native_editor::decoration::DecorationKind::Inline(style) => {
                            Some((item.bytes.clone(), style.background))
                        }
                        _ => None,
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default()
    };
    wait(
        application,
        &context,
        "typescript highlights",
        |application| highlights(application).len() == 3,
    );
    let written = NAVIGATION.find("\ntotal =").unwrap() + 1;
    let read = NAVIGATION.rfind("total").unwrap();
    let painted = highlights(application);
    assert_eq!(
        painted
            .iter()
            .map(|(bytes, _)| bytes.clone())
            .collect::<Vec<_>>(),
        [total..total + 5, written..written + 5, read..read + 5]
    );
    assert_eq!(painted[0].1, painted[1].1, "both assignments are writes");
    assert_ne!(painted[1].1, painted[2].1, "the read is a text highlight");

    let scale = NAVIGATION.find("scale").unwrap();
    let scale_word = scale..scale + "scale".len();
    assert_eq!(
        hover(
            application,
            &context,
            &tab,
            view,
            scale + 1,
            "typescript hover"
        ),
        [scale_word]
    );
    let output = paint(application, &context, Vec::new());
    assert!(text_contains(&output, SCALE_DETAIL));
    assert!(text_contains(&output, SCALE_DOCUMENTATION));
    paint(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );

    place_cursor(application, view, NAVIGATION.len());
    focus(application, &context, view);
    paint(application, &context, vec![egui::Event::Text(".".into())]);
    wait(
        application,
        &context,
        "typescript member completion on the trigger",
        |application| {
            has_typescript_group(application, view) && labels(application, view).len() == 3
        },
    );
    let mut candidates = application
        .editor_state
        .editor_completion
        .candidates(&application.store, view)
        .unwrap()
        .into_iter()
        .map(|candidate| (candidate.item.label.clone(), candidate.item.kind))
        .collect::<Vec<_>>();
    candidates.sort_by(|left, right| left.0.cmp(&right.0));
    assert_eq!(
        candidates,
        [
            (
                "scale".to_owned(),
                Some(taide_native_editor::completion::CompletionItemKind::FUNCTION)
            ),
            (
                "x".to_owned(),
                Some(taide_native_editor::completion::CompletionItemKind::FIELD)
            ),
            (
                "y".to_owned(),
                Some(taide_native_editor::completion::CompletionItemKind::FIELD)
            ),
        ]
    );
    wait(
        application,
        &context,
        "focused candidate resolves",
        |application| {
            application
                .editor_state
                .editor_completion
                .typescript_detail(view, "scale")
                .is_some()
        },
    );
    let detail = application
        .editor_state
        .editor_completion
        .typescript_detail(view, "scale")
        .unwrap();
    assert_eq!(
        (detail.detail.as_str(), detail.documentation.as_str()),
        (SCALE_DETAIL, SCALE_DOCUMENTATION)
    );
    application.editor_state.editor_completion.queue_command(
        view,
        taide_native_editor::completion::Command::ToggleDetails,
    );
    paint(application, &context, Vec::new());
    let output = paint(application, &context, Vec::new());
    assert!(text_contains(&output, SCALE_DETAIL));
    assert!(text_contains(&output, SCALE_DOCUMENTATION));
    paint(
        application,
        &context,
        key(egui::Key::Tab, egui::Modifiers::NONE),
    );
    assert_eq!(text(application, document), format!("{NAVIGATION}.scale"));

    paint(application, &context, vec![egui::Event::Text("(".into())]);
    let signature = |application: &NativeApplication| match application
        .editor_state
        .editor_documentation
        .payload(
            &application.store,
            view,
            crate::editor_documentation::Kind::Signature,
        ) {
        Some(crate::editor_documentation::Payload::Signature(signature)) => Some(
            signature
                .model
                .value()
                .signatures
                .iter()
                .map(|signature| signature.label.clone())
                .collect::<Vec<_>>(),
        ),
        _ => None,
    };
    wait(
        application,
        &context,
        "typescript signature help on the trigger",
        |application| signature(application).is_some(),
    );
    assert_eq!(
        signature(application).unwrap(),
        ["scale(by: number): Point"]
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), NAVIGATION);
    while application.store.undo(document).unwrap() {}
    assert_eq!(text(application, document), NAVIGATION);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_app_ts_정의_참조_peek_완성과_untitled_readonly_large_조건을_따르고_peek_닫힘이_완성을_취소한다()
 {
    use taide_native_editor::symbol_locations::{Command, Kind, Mode};
    let _turn = exclusive_engine_test();
    let mut fixture = fixture_with_language_and_setup(PEEK, "ts", isolate);
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let tab = fixture.tab.clone();
    let application = fixture.application.as_mut().unwrap();
    let owner = body_view(application, &path, &tab);
    wait(
        application,
        &context,
        "typescript service client",
        |application| serves(application, &snapshot(application, owner)),
    );
    let declaration = PEEK.find("helper").unwrap();
    let first = PEEK.find("helper(1)").unwrap();
    let second = PEEK.find("helper(2)").unwrap();
    let starts = |application: &NativeApplication| {
        let snapshot = snapshot(application, owner);
        application
            .editor_state
            .editor_locations
            .current(owner)
            .and_then(|session| session.model.as_ref())
            .map(|model| {
                model
                    .targets()
                    .iter()
                    .map(|target| {
                        taide_native_editor::lsp::position_to_byte(&snapshot, target.range.start)
                            .unwrap()
                    })
                    .collect::<Vec<_>>()
            })
    };
    place_cursor(application, owner, second + 1);
    focus(application, &context, owner);
    application.editor_state.document_edits.push((
        tab.clone(),
        DocumentEdit::Location(Command::Request {
            kind: Kind::References,
            mode: Mode::Peek,
        }),
    ));
    wait(
        application,
        &context,
        "typescript references peek",
        |application| starts(application).is_some_and(|starts| starts.len() == 3),
    );
    assert_eq!(starts(application).unwrap(), [declaration, first, second]);
    application
        .editor_state
        .document_edits
        .push((tab.clone(), DocumentEdit::Location(Command::Close)));
    wait(
        application,
        &context,
        "references peek closed",
        |application| {
            application
                .editor_state
                .editor_locations
                .current(owner)
                .is_none()
        },
    );

    place_cursor(application, owner, first + 1);
    focus(application, &context, owner);
    application.editor_state.document_edits.push((
        tab.clone(),
        DocumentEdit::Location(Command::Request {
            kind: Kind::Definition,
            mode: Mode::Peek,
        }),
    ));
    wait(
        application,
        &context,
        "typescript definition peek",
        |application| {
            application
                .editor_state
                .editor_locations
                .current(owner)
                .is_some_and(|session| session.preview.is_some())
        },
    );
    assert_eq!(starts(application).unwrap(), [declaration]);
    let preview = application
        .editor_state
        .editor_locations
        .current(owner)
        .unwrap()
        .preview
        .unwrap();
    place_cursor(application, preview, PEEK.len());
    trigger_completion(application, &context, preview, "toFixed", "peek completion");
    let pending = application
        .editor_state
        .editor_completion
        .request(&application.store, preview)
        .unwrap()
        .clone();
    application
        .editor_state
        .document_edits
        .push((tab.clone(), DocumentEdit::Location(Command::Close)));
    wait(
        application,
        &context,
        "definition peek closed",
        |application| {
            application
                .editor_state
                .editor_locations
                .current(owner)
                .is_none()
                && pending.is_cancelled()
        },
    );

    let file = snapshot(application, owner);
    let mut readonly = file.clone();
    readonly.metadata.read_only = true;
    assert_eq!(
        hover_providers(application, &fixture.project, &readonly),
        HashSet::from([crate::editor_typescript::provider()])
    );
    let mut large = file.clone();
    large.metadata.tier = taide_model::file::FileSizeTier::Large;
    assert!(!serves(application, &large));
    assert!(hover_providers(application, &fixture.project, &large).is_empty());
    assert!(
        application
            .editor_state
            .lsp
            .as_ref()
            .unwrap()
            .location_providers(&fixture.project, &large, Kind::Definition)
            .is_empty()
    );

    let pane = application.controller.snapshot().layouts[&fixture.project]
        .focused_pane
        .clone();
    let (untitled_tab, _, untitled) = crate::application::json_tests::new_untitled(
        application,
        &context,
        &fixture.project,
        &pane,
        PEEK,
        "typescript",
    );
    wait(
        application,
        &context,
        "untitled typescript client",
        |application| serves(application, &snapshot(application, untitled)),
    );
    assert!(matches!(
        snapshot(application, untitled).key,
        taide_native_editor::document::DocumentKey::Untitled(_)
    ));
    let helper_word = declaration..declaration + "helper".len();
    assert_eq!(
        hover(
            application,
            &context,
            &untitled_tab,
            untitled,
            declaration + 1,
            "untitled typescript hover"
        ),
        [helper_word]
    );
    place_cursor(application, untitled, PEEK.len());
    trigger_completion(
        application,
        &context,
        untitled,
        "toFixed",
        "untitled completion",
    );
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_app_vtsls_세션이_typescript를_소유하는_동안_내장_서비스를_모두_멈추고_끝나면_다시_공급한다()
{
    let _turn = exclusive_engine_test();
    let mut fixture = fixture_with_language_and_setup(BROKEN, "ts", isolate);
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    wait(
        application,
        &context,
        "built-in typescript service before the session",
        |application| {
            has_builtin_symbols(application, document) && !problems(application).is_empty()
        },
    );
    let directory = fixture_directory(&path);
    let bin = directory.join("bin");
    let mock = crate::lsp_mock::path();
    assert!(mock.is_file());
    let mock = mock.to_str().unwrap().replace('\'', "'\\''");
    let executable = bin.join("vtsls");
    std::fs::write(
        &executable,
        format!("#!/bin/sh\nexec '{mock}' {MOCK_MODE}\n"),
    )
    .unwrap();
    std::fs::set_permissions(
        &executable,
        std::fs::Permissions::from_mode(EXECUTABLE_MODE),
    )
    .unwrap();
    std::fs::write(directory.join("project").join("package.json"), "{}").unwrap();
    reconnect(application, &bin);
    wait(
        application,
        &context,
        "session owns typescript",
        |application| {
            application
                .editor_state
                .lsp
                .as_ref()
                .is_some_and(|lsp| lsp.session_language_ids().contains("typescript"))
                && application
                    .editor_state
                    .typescript
                    .symbol_documents()
                    .is_empty()
                && !has_builtin_symbols(application, document)
                && problems(application).is_empty()
        },
    );
    let owned = application.store.documents().snapshot(document).unwrap();
    assert!(!serves(application, &owned));
    assert!(
        !hover_providers(application, &fixture.project, &owned)
            .contains(&crate::editor_typescript::provider())
    );
    assert_eq!(
        edit_providers(application, &fixture.project, &owned),
        [false; 4]
    );
    let empty = directory.join("empty");
    std::fs::create_dir_all(&empty).unwrap();
    reconnect(application, &empty);
    wait(
        application,
        &context,
        "built-in typescript service after the session",
        |application| {
            has_builtin_symbols(application, document) && !problems(application).is_empty()
        },
    );
    assert_eq!(problems(application)[0].1.as_deref(), Some("1109"));
    let released = application.store.documents().snapshot(document).unwrap();
    assert!(serves(application, &released));
    assert!(
        hover_providers(application, &fixture.project, &released)
            .contains(&crate::editor_typescript::provider())
    );
    assert_eq!(
        edit_providers(application, &fixture.project, &released),
        [true; 4]
    );
}

const FORMAT_SOURCE: &str = "let x=1;\nif(x){x++}\nconst  spaced  =  2;\n";
const FORMATTED: &str = "let x = 1;\nif (x) { x++ }\nconst spaced = 2;\n";
const FIRST_LINE_FORMATTED: &str = "let x = 1;\nif(x){x++}\nconst  spaced  =  2;\n";
const OPEN_BLOCK: &str = "if(x){x++\n";
const CLOSED_BLOCK: &str = "if(x){x++}\n";
const FORMATTED_BLOCK: &str = "if (x) { x++ }\n";
const OPEN_STATEMENT: &str = "let x=1\n";
const CLOSED_STATEMENT: &str = "let x=1;\n";
const FORMATTED_STATEMENT: &str = "let x = 1;\n";
const LINE_SOURCE: &str = "const  spaced  =  2;";
const BROKEN_LINE: &str = "const  spaced  =  2;\n";
const FORMATTED_LINE: &str = "const spaced = 2;\n";
const PASTED_STATEMENT: &str = "let x=1;";
const PASTED_FORMATTED: &str = "let x = 1;";
const RENAME_FILE: &str = "function add(left: number, right: number): number { return left + right; }\nconst sum = add(1, 2);\n";
const RENAMED_FILE: &str = "function plus(left: number, right: number): number { return left + right; }\nconst sum = plus(1, 2);\n";
const RENAME_UNTITLED: &str = "const other = add(3, 4);\nconst top = Math.max(other, 1);\n";
const RENAMED_UNTITLED: &str = "const other = plus(3, 4);\nconst top = Math.max(other, 1);\n";
const QUICK_FIX: &str = "const value = { a: 1; b: 2 };\nconst list = [1, 2];\n";
const QUICK_FIXED: &str = "const value = { a: 1, b: 2 };\nconst list = [1, 2];\n";
const QUICK_FIX_TITLE: &str = "Change ';' to ','";
const NO_CODE_ACTIONS: &str = "No code actions available";
const SCRIPT: &str = "function triple(a){return a*3}\ntriple( 2 );\n";
const SCRIPT_FORMATTED: &str = "function triple(a) { return a * 3 }\ntriple(2);\n";
const SCRIPT_RENAMED: &str = "function thrice(a){return a*3}\nthrice( 2 );\n";

fn edit_providers(
    application: &NativeApplication,
    project: &ProjectId,
    snapshot: &taide_native_editor::document::DocumentSnapshot,
) -> [bool; 4] {
    let lsp = application.editor_state.lsp.as_ref().unwrap();
    let provider = crate::editor_typescript::provider();
    [
        application
            .editor_state
            .editor_formatting
            .is_eligible(snapshot),
        crate::editor_rename_controller::providers(lsp, project, snapshot).contains(&provider),
        lsp.code_action_providers(
            project,
            snapshot,
            taide_native_ui::editor_code_actions::Command::QuickFix,
        )
        .contains(&provider),
        lsp.inlay_hint_providers(project, snapshot)
            .contains(&provider),
    ]
}

fn select_bytes(application: &mut NativeApplication, view: ViewId, bytes: std::ops::Range<usize>) {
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

fn replace(application: &mut NativeApplication, view: ViewId, replacement: &str) {
    let document = application.store.views().get(view).unwrap().document;
    let current = application.store.documents().snapshot(document).unwrap();
    application
        .store
        .apply(
            document,
            taide_native_editor::store::Transaction {
                revision: current.revision,
                edits: vec![taide_native_editor::document::Edit {
                    bytes: 0..current.rope.len_bytes(),
                    text: replacement.into(),
                }],
                group: taide_native_editor::document::UndoGroup(1),
                origin: Some(view),
                selection_after: None,
            },
        )
        .unwrap();
}

fn is_unsaved_tab(application: &NativeApplication, tab: &TabId) -> bool {
    application
        .services
        .state
        .layouts
        .read()
        .values()
        .flat_map(taide_layout::service::all_roots)
        .flat_map(crate::tabs::tabs_in)
        .any(|open| &open.id == tab && open.dirty)
}

fn rename_with_f2(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
    byte: usize,
    current: &str,
    name: &str,
) {
    place_cursor(application, view, byte);
    focus(application, context, view);
    paint(
        application,
        context,
        key(egui::Key::F2, egui::Modifiers::NONE),
    );
    wait(
        application,
        context,
        "built-in rename prepared",
        |application| {
            application
                .editor_state
                .editor_rename
                .state
                .prepared()
                .is_some_and(|(_, prepared)| prepared.name == current)
        },
    );
    paint(application, context, Vec::new());
    let mut events = vec![egui::Event::Text(name.into())];
    events.extend(key(egui::Key::Enter, egui::Modifiers::NONE));
    paint(application, context, events);
    wait(
        application,
        context,
        "built-in rename computed",
        |application| {
            !application
                .editor_state
                .editor_rename
                .is_computing_builtin()
        },
    );
}

#[test]
fn 실제_app_ts_파일은_외부서버없이_문서_선택_입력_붙여넣기_저장_포맷을_공급한다() {
    let _turn = exclusive_engine_test();
    let mut fixture = fixture_with_language_and_setup(FORMAT_SOURCE, "ts", isolate);
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    wait(
        application,
        &context,
        "typescript service client",
        |application| serves(application, &snapshot(application, view)),
    );
    assert!(
        application
            .editor_state
            .editor_formatting
            .is_eligible(&snapshot(application, view))
    );
    focus(application, &context, view);
    crate::application::selection_ranges_tests::run_palette(
        application,
        &context,
        "monaco.editor.action.formatDocument",
    );
    wait(
        application,
        &context,
        "typescript document format",
        |application| text(application, document) == FORMATTED,
    );
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), FORMAT_SOURCE);

    select_bytes(application, view, 0..PASTED_STATEMENT.len());
    focus(application, &context, view);
    crate::application::selection_ranges_tests::run_palette(
        application,
        &context,
        "monaco.editor.action.formatSelection",
    );
    wait(
        application,
        &context,
        "typescript selection format",
        |application| text(application, document) == FIRST_LINE_FORMATTED,
    );
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), FORMAT_SOURCE);

    let (on_type, paste) = {
        let mut settings = application.services.state.settings.write();
        let flags = (
            settings.editor_format_on_type,
            settings.editor_format_on_paste,
        );
        settings.editor_format_on_type = true;
        settings.editor_format_on_paste = true;
        flags
    };
    for (source, cursor, events, typed, formatted) in [
        (
            OPEN_BLOCK,
            OPEN_BLOCK.len() - 1,
            vec![egui::Event::Text("}".into())],
            CLOSED_BLOCK,
            FORMATTED_BLOCK,
        ),
        (
            OPEN_STATEMENT,
            OPEN_STATEMENT.len() - 1,
            vec![egui::Event::Text(";".into())],
            CLOSED_STATEMENT,
            FORMATTED_STATEMENT,
        ),
        (
            LINE_SOURCE,
            LINE_SOURCE.len(),
            key(egui::Key::Enter, egui::Modifiers::NONE),
            BROKEN_LINE,
            FORMATTED_LINE,
        ),
    ] {
        replace(application, view, source);
        place_cursor(application, view, cursor);
        focus(application, &context, view);
        paint(application, &context, events);
        wait(
            application,
            &context,
            "typescript format on type",
            |application| text(application, document) == formatted,
        );
        assert!(application.store.undo(document).unwrap());
        assert_eq!(text(application, document), typed);
    }

    replace(application, view, FORMAT_SOURCE);
    select_bytes(application, view, 0..FORMAT_SOURCE.len());
    focus(application, &context, view);
    paint(
        application,
        &context,
        vec![egui::Event::Paste(PASTED_STATEMENT.into())],
    );
    wait(
        application,
        &context,
        "typescript paste format",
        |application| text(application, document) == PASTED_FORMATTED,
    );
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), PASTED_STATEMENT);
    {
        let mut settings = application.services.state.settings.write();
        settings.editor_format_on_type = on_type;
        settings.editor_format_on_paste = paste;
    }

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
    replace(application, view, FORMAT_SOURCE);
    let saved = application.store.save_snapshot(document).unwrap();
    assert!(application.submit(HostCommand::Editor(Command::Save {
        path: path.clone(),
        snapshot: saved,
    })));
    wait(
        application,
        &context,
        "typescript save format",
        |application| {
            !application
                .store
                .documents()
                .snapshot(document)
                .unwrap()
                .dirty
                && std::fs::read_to_string(&path).is_ok_and(|saved| saved == FORMATTED)
        },
    );
    {
        let mut settings = application.services.state.settings.write();
        settings.format_on_save = flags.0;
        settings.trim_trailing_whitespace_on_save = flags.1;
        settings.insert_final_newline_on_save = flags.2;
    }
    assert!(
        application.failure_log.logged.is_empty(),
        "{:?}",
        application.failure_log.logged
    );
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_app_ts_f2_rename은_열린_ts_문서를_함께_바꾸고_lib_이름은_거절한다() {
    let _turn = exclusive_engine_test();
    let mut fixture = fixture_with_language_and_setup(RENAME_FILE, "ts", isolate);
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let tab = fixture.tab.clone();
    let application = fixture.application.as_mut().unwrap();
    let file_view = body_view(application, &path, &tab);
    let file = application.store.views().get(file_view).unwrap().document;
    let pane = application.controller.snapshot().layouts[&fixture.project]
        .focused_pane
        .clone();
    let (untitled_tab, _, view) = crate::application::json_tests::new_untitled(
        application,
        &context,
        &fixture.project,
        &pane,
        RENAME_UNTITLED,
        "typescript",
    );
    let untitled = application.store.views().get(view).unwrap().document;
    wait(
        application,
        &context,
        "both typescript documents in the service",
        |application| {
            serves(application, &snapshot(application, view))
                && has_builtin_symbols(application, file)
                && has_builtin_symbols(application, untitled)
        },
    );
    {
        use taide_native_editor::symbol_locations::{Command, Kind, Mode};
        place_cursor(application, view, RENAME_UNTITLED.find("add").unwrap() + 1);
        focus(application, &context, view);
        application.editor_state.document_edits.push((
            untitled_tab.clone(),
            DocumentEdit::Location(Command::Request {
                kind: Kind::Definition,
                mode: Mode::Peek,
            }),
        ));
        let targets = |application: &NativeApplication| {
            application
                .editor_state
                .editor_locations
                .current(view)
                .and_then(|session| session.model.as_ref())
                .map(|model| {
                    model
                        .targets()
                        .iter()
                        .map(|target| {
                            (
                                crate::editor_locations::file_path(&target.uri)
                                    .and_then(|target| target.file_name().map(ToOwned::to_owned)),
                                target.range.start,
                            )
                        })
                        .collect::<Vec<_>>()
                })
        };
        wait(
            application,
            &context,
            "typescript definition in the other document",
            |application| targets(application).is_some_and(|targets| !targets.is_empty()),
        );
        assert_eq!(
            targets(application).unwrap(),
            [(
                Path::new(&path).file_name().map(ToOwned::to_owned),
                taide_native_editor::lsp::Position::new(0, RENAME_FILE.find("add").unwrap() as u32)
            )]
        );
        application
            .editor_state
            .document_edits
            .push((untitled_tab.clone(), DocumentEdit::Location(Command::Close)));
        wait(
            application,
            &context,
            "definition peek closed",
            |application| {
                application
                    .editor_state
                    .editor_locations
                    .current(view)
                    .is_none()
            },
        );
    }
    rename_with_f2(
        application,
        &context,
        view,
        RENAME_UNTITLED.find("add").unwrap() + 1,
        "add",
        "plus",
    );
    assert_eq!(text(application, untitled), RENAMED_UNTITLED);
    assert_eq!(text(application, file), RENAMED_FILE);
    wait(
        application,
        &context,
        "every renamed tab is unsaved",
        |application| {
            is_unsaved_tab(application, &untitled_tab) && is_unsaved_tab(application, &tab)
        },
    );
    assert!(
        application.failure_log.logged.is_empty(),
        "{:?}",
        application.failure_log.logged
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), RENAME_FILE);
    assert!(application.store.undo(untitled).unwrap());
    assert_eq!(text(application, untitled), RENAME_UNTITLED);
    assert!(application.store.undo(file).unwrap());
    assert_eq!(text(application, file), RENAME_FILE);

    rename_with_f2(
        application,
        &context,
        view,
        RENAME_UNTITLED.find("Math").unwrap() + 1,
        "Math",
        "M2",
    );
    assert_eq!(text(application, untitled), RENAME_UNTITLED);
    assert_eq!(text(application, file), RENAME_FILE);
    assert!(
        application.failure_log.logged.is_empty(),
        "{:?}",
        application.failure_log.logged
    );
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_app은_다른_편집기의_peek가_보여_주는_파일의_탭도_오류_없이_닫고_문서를_놓는다() {
    use taide_native_editor::symbol_locations::{Command, Kind, Mode};
    let _turn = exclusive_engine_test();
    let mut fixture = fixture_with_language_and_setup(RENAME_FILE, "ts", isolate);
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let tab = fixture.tab.clone();
    let application = fixture.application.as_mut().unwrap();
    let file = application.files[&path].id;
    let pane = application.controller.snapshot().layouts[&fixture.project]
        .focused_pane
        .clone();
    let (untitled_tab, _, view) = crate::application::json_tests::new_untitled(
        application,
        &context,
        &fixture.project,
        &pane,
        RENAME_UNTITLED,
        "typescript",
    );
    wait(
        application,
        &context,
        "both typescript documents in the service",
        |application| {
            serves(application, &snapshot(application, view))
                && has_builtin_symbols(application, file)
        },
    );
    place_cursor(application, view, RENAME_UNTITLED.find("add").unwrap() + 1);
    focus(application, &context, view);
    application.editor_state.document_edits.push((
        untitled_tab,
        DocumentEdit::Location(Command::Request {
            kind: Kind::Definition,
            mode: Mode::Peek,
        }),
    ));
    wait(
        application,
        &context,
        "peek shows the other file",
        |application| {
            application
                .editor_state
                .editor_locations
                .preview_views()
                .iter()
                .any(|preview| {
                    application
                        .store
                        .views()
                        .get(*preview)
                        .is_some_and(|preview| preview.document == file)
                })
        },
    );

    application.request_tab_close(tab);
    wait(
        application,
        &context,
        "peeked file tab closed",
        |application| application.editor_state.pending_tab_close.is_none(),
    );

    assert!(!application.files.contains_key(&path));
    assert!(application.store.documents().snapshot(file).is_err());
    assert!(
        application.failure_log.logged.is_empty(),
        "{:?}",
        application.failure_log.logged
    );
    assert!(
        application
            .toasts
            .inspection()
            .iter()
            .all(|toast| toast.kind != taide_native_ui::toast::Kind::Error)
    );
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_app_ts_빠른수정은_syntax_marker의_수정을_적용하고_inlay_hint와_readonly_large_조건을_따른다()
 {
    let _turn = exclusive_engine_test();
    let mut fixture = fixture_with_language_and_setup(QUICK_FIX, "ts", isolate);
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    wait(
        application,
        &context,
        "typescript syntax markers",
        |application| !problems(application).is_empty(),
    );
    let quick_fix = |application: &mut NativeApplication, byte: usize| {
        place_cursor(application, view, byte);
        focus(application, &context, view);
        paint(
            application,
            &context,
            key(
                egui::Key::Period,
                egui::Modifiers::MAC_CMD | egui::Modifiers::COMMAND,
            ),
        );
    };
    let listed = |application: &NativeApplication| {
        application
            .editor_state
            .editor_code_actions
            .state
            .listed(&application.store, view)
            .map(|(_, actions, menu_open)| {
                (
                    actions
                        .iter()
                        .map(|action| action.title.clone())
                        .collect::<Vec<_>>(),
                    menu_open,
                )
            })
    };
    quick_fix(application, QUICK_FIX.find(';').unwrap());
    wait(
        application,
        &context,
        "typescript quick fix menu",
        |application| listed(application).is_some_and(|(_, open)| open),
    );
    assert_eq!(listed(application).unwrap().0, [QUICK_FIX_TITLE.to_owned()]);
    paint(
        application,
        &context,
        key(egui::Key::Enter, egui::Modifiers::NONE),
    );
    wait(
        application,
        &context,
        "typescript quick fix applied",
        |application| text(application, document) == QUICK_FIXED,
    );
    wait(
        application,
        &context,
        "the fixed tab is unsaved",
        |application| is_unsaved_tab(application, &fixture.tab),
    );
    assert!(
        application.failure_log.logged.is_empty(),
        "{:?}",
        application.failure_log.logged
    );
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), QUICK_FIX);

    quick_fix(application, 0);
    wait(
        application,
        &context,
        "no typescript quick fix away from the marker",
        |application| {
            application.editor_state.surface.message.visible_text(view) == Some(NO_CODE_ACTIONS)
        },
    );
    paint(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    assert_eq!(text(application, document), QUICK_FIX);

    let file = snapshot(application, view);
    assert_eq!(
        application
            .editor_state
            .lsp
            .as_ref()
            .unwrap()
            .inlay_hint_providers(&fixture.project, &file),
        HashSet::from([crate::editor_typescript::provider()])
    );
    wait(
        application,
        &context,
        "typescript inlay hint request",
        |application| {
            application
                .editor_state
                .editor_inlay_hints
                .request(context.viewport_id(), view)
                .is_some()
        },
    );
    assert_eq!(
        edit_providers(application, &fixture.project, &file),
        [true; 4]
    );
    let mut readonly = file.clone();
    readonly.metadata.read_only = true;
    assert_eq!(
        edit_providers(application, &fixture.project, &readonly),
        [true, true, false, true]
    );
    let mut large = file.clone();
    large.metadata.tier = taide_model::file::FileSizeTier::Large;
    assert_eq!(
        edit_providers(application, &fixture.project, &large),
        [false; 4]
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), QUICK_FIX);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_app_js_파일은_javascript_서비스로_문서_포맷과_f2_rename을_공급한다() {
    let _turn = exclusive_engine_test();
    let mut fixture = fixture_with_language_and_setup(SCRIPT, "js", isolate);
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    wait(
        application,
        &context,
        "javascript service client",
        |application| serves(application, &snapshot(application, view)),
    );
    focus(application, &context, view);
    crate::application::selection_ranges_tests::run_palette(
        application,
        &context,
        "monaco.editor.action.formatDocument",
    );
    wait(
        application,
        &context,
        "javascript document format",
        |application| text(application, document) == SCRIPT_FORMATTED,
    );
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), SCRIPT);
    rename_with_f2(
        application,
        &context,
        view,
        SCRIPT.find("triple").unwrap() + 1,
        "triple",
        "thrice",
    );
    assert_eq!(text(application, document), SCRIPT_RENAMED);
    assert!(
        application.failure_log.logged.is_empty(),
        "{:?}",
        application.failure_log.logged
    );
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), SCRIPT);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

const FORMAT_DOCUMENT_LABEL: &str = "Format Document";
const FORMAT_SELECTION_LABEL: &str = "Format Selection";
const FORMAT_DOCUMENT_COMMAND: &str = "monaco.editor.action.formatDocument";
const JSON_SOURCE: &str = "{\"a\":1}";
const SCRIPT_NAVIGATION: &str = "/** @param {number} a the input */\nfunction triple(a) { return a * 3; }\nconst sum = triple(1) + triple(2);\n[1, 2]";
const TRIPLE_DETAIL: &str = "function triple(a: number): number";
const ARRAY_MEMBERS: [&str; 2] = ["concat", "filter"];
const MIXED_BROKEN: &str = "let a = 1;\r\nlet b = 2;\nlet c = 3;\r\nconst x = ;\n";
const MIXED_FORMAT: &str = "let x=1;\r\nif(x){x++}\nconst  spaced  =  2;\r\n";
const MIXED_FORMATTED: &str = "let x = 1;\r\nif (x) { x++ }\nconst spaced = 2;\r\n";
const MIXED_RENAME: &str = "function add(left: number, right: number): number { return left + right; }\r\nconst sum = add(1, 2);\nconst again = add(3, 4);\r\n";
const MIXED_RENAMED: &str = "function plus(left: number, right: number): number { return left + right; }\r\nconst sum = plus(1, 2);\nconst again = plus(3, 4);\r\n";
const MIXED_AGAIN: &str = "again = add(3, 4)";

fn open_menu(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
) -> egui::FullOutput {
    focus(application, context, view);
    paint(application, context, Vec::new());
    paint(
        application,
        context,
        key(egui::Key::F10, egui::Modifiers::SHIFT),
    )
}

fn run_menu(
    application: &mut NativeApplication,
    context: &egui::Context,
    view: ViewId,
    label: &str,
) {
    let opened = open_menu(application, context, view);
    assert!(text_contains(&opened, label), "menu without {label}");
    let mut events = vec![egui::Event::Text(label.into())];
    events.extend(key(egui::Key::Enter, egui::Modifiers::NONE));
    paint(application, context, events);
}

fn peek_starts(application: &NativeApplication, owner: ViewId) -> Option<Vec<usize>> {
    let snapshot = snapshot(application, owner);
    application
        .editor_state
        .editor_locations
        .current(owner)
        .and_then(|session| session.model.as_ref())
        .map(|model| {
            model
                .targets()
                .iter()
                .map(|target| {
                    taide_native_editor::lsp::position_to_byte(&snapshot, target.range.start)
                        .unwrap()
                })
                .collect()
        })
}

fn observe_tier(
    application: &mut NativeApplication,
    path: &str,
    document: DocumentId,
    tier: taide_model::file::FileSizeTier,
) {
    let mut file = taide_file::service::open_file(Path::new(path), &[], false).unwrap();
    file.tier = tier;
    application
        .store
        .observe_file(document, Path::new(path), file)
        .unwrap();
}

#[test]
fn 실제_app_ts_본문_메뉴는_내장_포맷의_문서_선택_포맷을_보이고_실행하며_json_내장_포맷도_같다() {
    let _turn = exclusive_engine_test();
    let mut fixture = fixture_with_language_and_setup(FORMAT_SOURCE, "ts", isolate);
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    wait(
        application,
        &context,
        "typescript service client",
        |application| serves(application, &snapshot(application, view)),
    );
    place_cursor(application, view, 0);
    let menu = open_menu(application, &context, view);
    assert!(text_contains(&menu, FORMAT_DOCUMENT_LABEL));
    assert!(!text_contains(&menu, FORMAT_SELECTION_LABEL));
    paint(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );

    select_bytes(application, view, 0..PASTED_STATEMENT.len());
    run_menu(application, &context, view, FORMAT_SELECTION_LABEL);
    wait(
        application,
        &context,
        "typescript menu selection format",
        |application| text(application, document) == FIRST_LINE_FORMATTED,
    );
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), FORMAT_SOURCE);

    place_cursor(application, view, 0);
    run_menu(application, &context, view, FORMAT_DOCUMENT_LABEL);
    wait(
        application,
        &context,
        "typescript menu document format",
        |application| text(application, document) == FORMATTED,
    );
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), FORMAT_SOURCE);
    assert!(
        application.failure_log.logged.is_empty(),
        "{:?}",
        application.failure_log.logged
    );

    let pane = application.controller.snapshot().layouts[&fixture.project]
        .focused_pane
        .clone();
    let (_, _, json) = crate::application::json_tests::new_untitled(
        application,
        &context,
        &fixture.project,
        &pane,
        JSON_SOURCE,
        "json",
    );
    let menu = open_menu(application, &context, json);
    assert!(text_contains(&menu, FORMAT_DOCUMENT_LABEL));
    paint(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_app_js_파일은_javascript_서비스로_hover_완성_정의_참조와_메뉴_포맷을_공급한다() {
    use taide_native_editor::symbol_locations::{Command, Kind, Mode};
    let _turn = exclusive_engine_test();
    let mut fixture = fixture_with_language_and_setup(SCRIPT_NAVIGATION, "js", isolate);
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let tab = fixture.tab.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &tab);
    let document = application.store.views().get(view).unwrap().document;
    wait(
        application,
        &context,
        "javascript service client",
        |application| serves(application, &snapshot(application, view)),
    );
    assert_eq!(
        hover_providers(application, &fixture.project, &snapshot(application, view)),
        HashSet::from([crate::editor_typescript::provider()])
    );
    let declaration = SCRIPT_NAVIGATION.find("triple").unwrap();
    let first = SCRIPT_NAVIGATION.find("triple(1)").unwrap();
    let second = SCRIPT_NAVIGATION.find("triple(2)").unwrap();
    let triple_word = first..first + "triple".len();
    assert_eq!(
        hover(
            application,
            &context,
            &tab,
            view,
            first + 1,
            "javascript hover"
        ),
        [triple_word]
    );
    let output = paint(application, &context, Vec::new());
    assert!(text_contains(&output, TRIPLE_DETAIL));
    paint(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );

    for (byte, kind, expected) in [
        (
            second + 1,
            Kind::References,
            vec![declaration, first, second],
        ),
        (first + 1, Kind::Definition, vec![declaration]),
    ] {
        place_cursor(application, view, byte);
        focus(application, &context, view);
        application.editor_state.document_edits.push((
            tab.clone(),
            DocumentEdit::Location(Command::Request {
                kind,
                mode: Mode::Peek,
            }),
        ));
        wait(
            application,
            &context,
            "javascript location peek",
            |application| peek_starts(application, view).is_some_and(|starts| !starts.is_empty()),
        );
        assert_eq!(
            peek_starts(application, view).unwrap(),
            expected,
            "{kind:?}"
        );
        application
            .editor_state
            .document_edits
            .push((tab.clone(), DocumentEdit::Location(Command::Close)));
        wait(
            application,
            &context,
            "javascript location peek closed",
            |application| {
                application
                    .editor_state
                    .editor_locations
                    .current(view)
                    .is_none()
            },
        );
    }

    place_cursor(application, view, SCRIPT_NAVIGATION.len());
    focus(application, &context, view);
    paint(application, &context, vec![egui::Event::Text(".".into())]);
    wait(
        application,
        &context,
        "javascript member completion on the trigger",
        |application| {
            has_typescript_group(application, view)
                && ARRAY_MEMBERS.iter().all(|member| {
                    labels(application, view)
                        .iter()
                        .any(|label| label == member)
                })
        },
    );
    paint(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    while application.store.undo(document).unwrap() {}
    assert_eq!(text(application, document), SCRIPT_NAVIGATION);

    let menu = open_menu(application, &context, view);
    assert!(text_contains(&menu, FORMAT_DOCUMENT_LABEL));
    paint(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    assert_eq!(std::fs::read_to_string(&path).unwrap(), SCRIPT_NAVIGATION);
    assert!(
        application.failure_log.logged.is_empty(),
        "{:?}",
        application.failure_log.logged
    );
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_app_ts_large_등급_문서는_내장_서비스_요청을_보내지_않고_normal로_돌아오면_다시_공급한다() {
    use taide_model::file::FileSizeTier;
    let _turn = exclusive_engine_test();
    let mut fixture = fixture_with_language_and_setup(BROKEN, "ts", isolate);
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let tab = fixture.tab.clone();
    let application = fixture.application.as_mut().unwrap();
    quiesce_file_observations(application, &context, &fixture.project);
    let view = body_view(application, &path, &tab);
    let document = application.store.views().get(view).unwrap().document;
    wait(
        application,
        &context,
        "built-in typescript service before the large tier",
        |application| {
            has_builtin_symbols(application, document) && !problems(application).is_empty()
        },
    );
    observe_tier(application, &path, document, FileSizeTier::Large);
    wait(
        application,
        &context,
        "large document leaves the built-in service",
        |application| {
            !application
                .editor_state
                .typescript
                .symbol_documents()
                .contains(&document)
                && !has_builtin_symbols(application, document)
                && problems(application).is_empty()
        },
    );
    let large = snapshot(application, view);
    assert_eq!(large.metadata.tier, FileSizeTier::Large);
    assert!(!large.metadata.read_only);
    assert!(!serves(application, &large));

    let kept = BROKEN.find("Kept").unwrap();
    place_cursor(application, view, kept + 1);
    application.editor_state.document_edits.push((
        tab.clone(),
        DocumentEdit::Documentation(taide_native_editor::documentation::Command::ShowHover),
    ));
    focus(application, &context, view);
    wait(
        application,
        &context,
        "large document hover settles",
        |application| {
            !application.editor_state.editor_documentation.pending(
                &application.store,
                view,
                crate::editor_documentation::Kind::Hover,
            )
        },
    );
    assert!(
        application
            .editor_state
            .editor_documentation
            .request(
                &application.store,
                view,
                crate::editor_documentation::Kind::Hover
            )
            .is_none()
    );

    place_cursor(application, view, BROKEN.len());
    focus(application, &context, view);
    application
        .editor_state
        .editor_completion
        .queue_command(view, taide_native_editor::completion::Command::Trigger);
    paint(application, &context, Vec::new());
    wait(
        application,
        &context,
        "large document completion settles",
        |application| {
            !application
                .editor_state
                .editor_completion
                .pending(&application.store, view)
        },
    );
    assert!(!has_typescript_group(application, view));
    paint(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );

    place_cursor(application, view, kept + 1);
    focus(application, &context, view);
    paint(
        application,
        &context,
        key(egui::Key::F2, egui::Modifiers::NONE),
    );
    wait(
        application,
        &context,
        "large document rename settles",
        |application| {
            !application
                .editor_state
                .editor_rename
                .is_computing_builtin()
        },
    );
    assert!(
        application
            .editor_state
            .editor_rename
            .state
            .prepared()
            .is_none()
    );
    assert!(
        !application
            .editor_state
            .editor_rename
            .is_computing_builtin()
    );

    application.commands_state.palette.open(
        &context,
        taide_native_ui::command_registry::PaletteEntry::Commands,
    );
    paint(application, &context, Vec::new());
    paint(application, &context, Vec::new());
    let label = crate::command_registry::registry()
        .unwrap()
        .command(FORMAT_DOCUMENT_COMMAND)
        .unwrap()
        .label(&application.locale);
    paint(application, &context, vec![egui::Event::Text(label)]);
    assert!(
        application
            .commands_state
            .palette
            .inspection()
            .rows
            .iter()
            .any(|row| row.key == FORMAT_DOCUMENT_COMMAND && !row.is_enabled),
        "{:?}",
        application.commands_state.palette.inspection()
    );
    paint(
        application,
        &context,
        key(egui::Key::Escape, egui::Modifiers::NONE),
    );
    assert_eq!(text(application, document), BROKEN);

    observe_tier(application, &path, document, FileSizeTier::Normal);
    wait(
        application,
        &context,
        "normal document returns to the built-in service",
        |application| {
            has_builtin_symbols(application, document) && !problems(application).is_empty()
        },
    );
    let kept_word = kept..kept + "Kept".len();
    assert_eq!(
        hover(
            application,
            &context,
            &tab,
            view,
            kept + 1,
            "typescript hover after the large tier"
        ),
        [kept_word]
    );
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}

#[test]
fn 실제_app_ts_섞인_줄바꿈_문서의_진단_심볼_포맷_rename_위치는_원문_줄바꿈과_맞는다() {
    let _turn = exclusive_engine_test();
    let mut fixture = fixture_with_language_and_setup(MIXED_BROKEN, "ts", isolate);
    let context = fixture.context.clone();
    let path = fixture.path.clone();
    let application = fixture.application.as_mut().unwrap();
    let view = body_view(application, &path, &fixture.tab);
    let document = application.store.views().get(view).unwrap().document;
    wait(
        application,
        &context,
        "mixed line ending syntax marker",
        |application| !problems(application).is_empty(),
    );
    let semicolon = MIXED_BROKEN.rfind(';').unwrap();
    assert_eq!(
        problems(application),
        [(
            "Expression expected.".to_owned(),
            Some("1109".to_owned()),
            None,
            Severity::Error,
            semicolon..semicolon + 1
        )]
    );

    replace(application, view, MIXED_FORMAT);
    focus(application, &context, view);
    crate::application::selection_ranges_tests::run_palette(
        application,
        &context,
        FORMAT_DOCUMENT_COMMAND,
    );
    wait(
        application,
        &context,
        "mixed line ending document format",
        |application| text(application, document) == MIXED_FORMATTED,
    );
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), MIXED_FORMAT);

    replace(application, view, MIXED_RENAME);
    let again = MIXED_RENAME.find(MIXED_AGAIN).unwrap();
    let declaration_end = MIXED_RENAME.find("\r\n").unwrap();
    let symbols = |application: &NativeApplication| {
        let snapshot = application.store.documents().snapshot(document).unwrap();
        application
            .editor_state
            .editor_symbols
            .builtin_model(&snapshot)
            .map(|model| {
                model
                    .symbols()
                    .iter()
                    .map(|symbol| (symbol.name.clone(), symbol.bytes.clone()))
                    .collect::<Vec<_>>()
            })
    };
    wait(
        application,
        &context,
        "mixed line ending symbols",
        |application| {
            symbols(application).is_some_and(|symbols| {
                symbols
                    .iter()
                    .any(|(name, bytes)| name == "again" && bytes.start == again)
            })
        },
    );
    let symbols = symbols(application).unwrap();
    assert!(
        symbols.contains(&("add".to_owned(), 0..declaration_end)),
        "{symbols:?}"
    );
    assert!(
        symbols.contains(&("again".to_owned(), again..again + MIXED_AGAIN.len())),
        "{symbols:?}"
    );
    rename_with_f2(
        application,
        &context,
        view,
        MIXED_RENAME.rfind("add").unwrap() + 1,
        "add",
        "plus",
    );
    assert_eq!(text(application, document), MIXED_RENAMED);
    assert!(
        application.failure_log.logged.is_empty(),
        "{:?}",
        application.failure_log.logged
    );
    assert!(application.store.undo(document).unwrap());
    assert_eq!(text(application, document), MIXED_RENAME);
    eframe::App::on_exit(application);
    assert_eq!(application.services.tasks.tracked_count(), 0);
}
