use super::*;
use taide_lsp::native::protocol::lsp_types::{CompletionItem, CompletionItemKind};
use taide_native_editor::completion::{Candidate, Candidates};

fn emmet_items(fixture: &Fixture) -> Vec<String> {
    fixture
        .state
        .candidates(&fixture.store, fixture.view)
        .unwrap_or_default()
        .into_iter()
        .filter(|candidate| {
            candidate
                .item
                .detail
                .as_deref()
                .is_some_and(|detail| detail.eq_ignore_ascii_case("Emmet abbreviation"))
        })
        .map(|candidate| candidate.item.label.clone())
        .collect()
}

fn settle_builtin(fixture: &mut Fixture) {
    let deadline = std::time::Instant::now() + CLIPBOARD_DEADLINE;
    while fixture
        .state
        .entries
        .get(&fixture.view)
        .is_some_and(|entry| entry.json.is_some())
    {
        assert!(std::time::Instant::now() < deadline);
        crate::idle_step::idle(&fixture.context);
        fixture.frame(Vec::new(), &[]);
    }
}

#[test]
fn native_emmet의_실제완성위젯은_여섯언어와_전체축약식_삽입_undo를_연결한다() {
    for (language, text, output) in [
        (
            "html",
            "div.foo>span",
            "<div class=\"foo\"><span></span></div>",
        ),
        ("heex", "div", "<div></div>"),
        (
            "javascriptreact",
            "div.foo",
            "<div className=\"foo\"></div>",
        ),
        (
            "typescriptreact",
            "div.foo",
            "<div className=\"foo\"></div>",
        ),
        ("css", "m10-20", "margin: 10px 20px;"),
        ("scss", "m10", "margin: 10px;"),
    ] {
        let mut fixture = Fixture::with_language(text, text.len(), Arc::from([]), language);
        fixture.frame(Vec::new(), &[Command::Trigger]);
        assert!(!emmet_items(&fixture).is_empty(), "{language}/{text}");
        let entry = fixture.state.entries.get(&fixture.view).unwrap();
        assert!(!entry.emmet.is_empty());
        for candidate in &entry.emmet {
            assert_eq!(candidate.document, fixture.document);
            assert_eq!(candidate.insert, 0..text.len());
            assert_eq!(candidate.replace, candidate.insert);
        }
        settle_builtin(&mut fixture);
        fixture.frame(Vec::new(), &[]);
        assert!(!fixture.geometry.rows.is_empty(), "{language}");
        assert!(fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]));
        assert_eq!(fixture.text(fixture.document), output, "{language}");
        assert!(fixture.store.undo(fixture.document).unwrap());
        assert_eq!(fixture.text(fixture.document), text);
    }
}

#[test]
fn native_json의_원본_트리거_문자_입력은_빠른제안_지연없이_내장_완성을_요청한다() {
    let text = "{\"$schema\": \"http://json-schema.org/draft-07/schema#\", }";
    let mut fixture = Fixture::with_language(text, text.len() - 1, Arc::from([]), "json");
    let snapshot = fixture
        .store
        .documents()
        .snapshot(fixture.document)
        .unwrap();
    assert_eq!(
        crate::editor_completion::json::triggers(&snapshot),
        [" ", ":", "\""]
    );
    fixture.frame(Vec::new(), &[]);
    assert!(!fixture.state.entries.contains_key(&fixture.view));
    fixture.frame(vec![Event::Text("\"".into())], &[]);
    assert!(fixture.state.entries.contains_key(&fixture.view));
    settle_builtin(&mut fixture);
    fixture.frame(Vec::new(), &[]);
    assert!(
        fixture
            .state
            .candidates(&fixture.store, fixture.view)
            .unwrap_or_default()
            .iter()
            .any(|candidate| candidate.item.label == "title")
    );
}

const TRIGGER_SNIPPET: &str = "snippet";
const QUICK_FRAMES: usize = 3;

fn trigger_snippets(language: &str) -> Arc<[SnippetFile]> {
    Arc::from([SnippetFile {
        file_name: format!("{language}.json"),
        snippets: BTreeMap::from([(
            "Synthetic".into(),
            SnippetEntry {
                prefix: SnippetStringOrList::Single(TRIGGER_SNIPPET.into()),
                body: SnippetStringOrList::Single("synthetic".into()),
                description: None,
                scope: None,
            },
        )]),
    }])
}

fn settled_labels(fixture: &mut Fixture) -> Vec<String> {
    for _ in 0..QUICK_FRAMES {
        fixture.frame(Vec::new(), &[]);
    }
    let deadline = std::time::Instant::now() + CLIPBOARD_DEADLINE;
    while fixture.state.pending(&fixture.store, fixture.view)
        || fixture
            .state
            .entries
            .get(&fixture.view)
            .is_some_and(|entry| entry.word_result.is_some())
    {
        assert!(std::time::Instant::now() < deadline);
        crate::idle_step::idle(&fixture.context);
        fixture.frame(Vec::new(), &[]);
    }
    fixture.frame(Vec::new(), &[]);
    fixture
        .state
        .candidates(&fixture.store, fixture.view)
        .unwrap_or_default()
        .into_iter()
        .map(|candidate| candidate.item.label.clone())
        .collect()
}

#[test]
fn trigger_글자로_시작한_제안은_그_글자를_선언한_공급자만_부르고_빈_목록이면_닫힌다() {
    let text = "[1, 2, \"alpha\"]";
    let mut fixture = Fixture::with_language(text, 3, trigger_snippets("json"), "json");
    fixture.frame(Vec::new(), &[]);
    fixture.frame(vec![Event::Text(" ".into())], &[]);
    assert_eq!(settled_labels(&mut fixture), Vec::<String>::new());
    assert!(!fixture.state.entries.contains_key(&fixture.view));
    assert!(fixture.geometry.rows.is_empty());
    assert!(fixture.frame(vec![key(Key::Enter, Modifiers::NONE)], &[]));
    assert!(fixture.text(fixture.document).starts_with("[1, \n"));

    let mut fixture = Fixture::with_language(text, 3, trigger_snippets("json"), "json");
    fixture.frame(Vec::new(), &[Command::Trigger]);
    assert_eq!(settled_labels(&mut fixture), [TRIGGER_SNIPPET]);

    let mut fixture = Fixture::with_language(text, 3, Arc::from([]), "json");
    fixture.frame(Vec::new(), &[Command::Trigger]);
    assert_eq!(settled_labels(&mut fixture), ["alpha"]);
}

#[test]
fn trigger_글자마다_선언한_내장_서비스와_emmet만_후보를_낸다() {
    let labels = |language: &str, text: &str, typed: &str, is_emmet_enabled: bool| {
        let byte = text.find('|').unwrap();
        let text = text.replace('|', "");
        let mut fixture = Fixture::with_language(&text, byte, trigger_snippets(language), language);
        fixture.services.state.settings.write().emmet_enabled = is_emmet_enabled;
        fixture.frame(Vec::new(), &[]);
        fixture.frame(vec![Event::Text(typed.into())], &[]);
        settled_labels(&mut fixture)
    };
    let html = labels("html", "<div></div>|", "<", true);
    assert!(html.iter().any(|label| label == "span"), "{html:?}");
    assert!(html.iter().all(|label| label != TRIGGER_SNIPPET));
    assert_eq!(labels("html", "<div|", ">", false), Vec::<String>::new());
    let json = labels(
        "json",
        "{\"$schema\": \"http://json-schema.org/draft-07/schema#\", |}",
        "\"",
        true,
    );
    assert!(json.iter().any(|label| label == "title"), "{json:?}");
    assert!(json.iter().all(|label| label != TRIGGER_SNIPPET));
    let emmet = labels("html", "ul>li*|", "3", true);
    assert_eq!(emmet, ["ul>li*3"]);
}

#[test]
fn 불완전한_내장_목록은_이어_친_글자로_그_서비스만_다시_부른다() {
    let mut fixture = Fixture::with_language("a { width }", 9, trigger_snippets("css"), "css");
    fixture.services.state.settings.write().emmet_enabled = false;
    fixture.frame(Vec::new(), &[]);
    fixture.frame(vec![Event::Text(":".into())], &[]);
    let first = settled_labels(&mut fixture);
    assert!(first.iter().any(|label| label == "auto"), "{first:?}");
    assert!(first.iter().all(|label| label != "7px"), "{first:?}");
    fixture.frame(vec![Event::Text("7".into())], &[]);
    let second = settled_labels(&mut fixture);
    assert!(second.iter().any(|label| label == "7px"), "{second:?}");
    fixture.frame(Vec::new(), &[]);
    assert!(!fixture.geometry.rows.is_empty());
}

#[test]
fn 단어를_잇는_trigger_글자는_원본처럼_모든_공급자를_부르는_빠른_제안을_따른다() {
    let mut fixture = Fixture::with_language("a { display }", 11, trigger_snippets("css"), "css");
    fixture.frame(Vec::new(), &[]);
    fixture.frame(vec![Event::Text(":".into())], &[]);
    let css = settled_labels(&mut fixture);
    assert!(css.iter().any(|label| label == "block"), "{css:?}");
    assert!(css.iter().any(|label| label == TRIGGER_SNIPPET), "{css:?}");
    let entry = &fixture.state.entries[&fixture.view];
    assert_eq!(entry.request.trigger, None);
}

#[test]
fn native_emmet의_설정과_standard_token은_후보를_즉시회수하고_오래된위젯을_거절한다() {
    let mut fixture = Fixture::with_language("div", 3, Arc::from([]), "html");
    fixture.frame(Vec::new(), &[Command::Trigger]);
    let old = fixture.state.entries[&fixture.view].widget_token;
    assert_eq!(emmet_items(&fixture), ["div"]);
    fixture.services.state.settings.write().emmet_enabled = false;
    fixture.frame(Vec::new(), &[]);
    assert!(emmet_items(&fixture).is_empty());
    assert_ne!(fixture.state.entries[&fixture.view].widget_token, old);
    fixture.services.state.settings.write().emmet_enabled = true;
    for kind in [
        TokenKind::Comment,
        TokenKind::String,
        TokenKind::Regex,
        TokenKind::Other,
    ] {
        fixture.syntax = Syntax(kind);
        fixture.frame(Vec::new(), &[]);
        assert_eq!(!emmet_items(&fixture).is_empty(), kind == TokenKind::Other);
    }
    assert_eq!(fixture.text(fixture.document), "div");
}

#[test]
fn native_emmet의_기존후보는_편집후_새축약식으로_다시생성한다() {
    let mut fixture = Fixture::with_language("div", 3, Arc::from([]), "html");
    assert!(fixture.services.state.settings.read().emmet_enabled);
    fixture.frame(Vec::new(), &[Command::Trigger]);
    fixture.frame(vec![Event::Text(".foo".into())], &[]);
    fixture.frame(Vec::new(), &[]);
    assert_eq!(emmet_items(&fixture), ["div.foo"]);
    assert_eq!(
        fixture.state.entries[&fixture.view].emmet[0].insert,
        0.."div.foo".len()
    );
    settle_builtin(&mut fixture);
    fixture.frame(Vec::new(), &[]);
    assert!(!fixture.geometry.rows.is_empty());
    assert!(fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]));
    assert_eq!(fixture.text(fixture.document), "<div class=\"foo\"></div>");
}

#[test]
fn native_emmet의_실제숫자_trigger는_css후보를_공급하고_꺼진설정에서는_호출하지않는다() {
    for enabled in [true, false] {
        let mut fixture = Fixture::with_language("m", 1, Arc::from([]), "css");
        fixture.services.state.settings.write().emmet_enabled = enabled;
        fixture.frame(Vec::new(), &[]);
        fixture.frame(vec![Event::Text("10".into())], &[]);
        fixture.frame(Vec::new(), &[]);
        assert_eq!(!emmet_items(&fixture).is_empty(), enabled);
        assert_eq!(fixture.text(fixture.document), "m10");
    }
}

#[test]
fn native_emmet의_다른문서_peek_수락은_소유문서를_보존한다() {
    let mut fixture = Fixture::with_language("div", 3, Arc::from([]), "html");
    let original = fixture.document;
    let source = fixture
        .store
        .open_untitled(TabId::new(), "m10", "css".into())
        .unwrap();
    let owner = fixture.view;
    let view = fixture
        .store
        .attach_view(
            ViewKey {
                window: "synthetic".into(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            source,
        )
        .unwrap();
    fixture
        .store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection { anchor: 3, head: 3 }],
            },
            ScrollPosition::default(),
            Vec::new(),
        )
        .unwrap();
    fixture.view = view;
    fixture.owner = owner;
    fixture.document = source;
    fixture.frame(Vec::new(), &[Command::Trigger]);
    settle_builtin(&mut fixture);
    fixture.frame(Vec::new(), &[]);
    assert!(fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]));
    assert_eq!(fixture.text(source), "margin: 10px;");
    assert_eq!(fixture.text(original), "div");
    assert_eq!(fixture.store.views().get(owner).unwrap().document, original);
    assert!(fixture.store.undo(source).unwrap());
    assert_eq!(fixture.text(source), "m10");
}

#[test]
fn native_emmet의_다중커서와_mirror는_실제문서에_한번의_undo로_삽입한다() {
    let mut fixture = Fixture::with_language("div\ndiv", 3, Arc::from([]), "html");
    let mirror = fixture
        .store
        .attach_view(
            ViewKey {
                window: "synthetic".into(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            fixture.document,
        )
        .unwrap();
    fixture
        .store
        .set_view_state(
            fixture.view,
            SelectionSet {
                primary: 0,
                selections: vec![
                    Selection { anchor: 3, head: 3 },
                    Selection { anchor: 7, head: 7 },
                ],
            },
            ScrollPosition::default(),
            Vec::new(),
        )
        .unwrap();
    fixture.frame(Vec::new(), &[Command::Trigger]);
    settle_builtin(&mut fixture);
    fixture.frame(Vec::new(), &[]);
    assert!(!fixture.geometry.rows.is_empty());
    assert!(fixture.frame(vec![key(Key::Tab, Modifiers::NONE)], &[]));
    assert_eq!(fixture.text(fixture.document), "<div></div>\n<div></div>");
    assert_eq!(
        fixture.store.views().get(mirror).unwrap().document,
        fixture.document
    );
    assert!(fixture.store.undo(fixture.document).unwrap());
    assert_eq!(fixture.text(fixture.document), "div\ndiv");
}

#[test]
fn native_emmet의_tier와_readonly_변경은_revision이같아도_이전요청을_회수한다() {
    for (tier, read_only) in [
        (FileSizeTier::Large, false),
        (FileSizeTier::ReadOnly, false),
        (FileSizeTier::Normal, true),
    ] {
        let mut fixture = Fixture::with_language("div", 3, Arc::from([]), "html");
        let path = fixture.directory.join("source.html");
        let file = OpenedFile {
            path: path.to_string_lossy().into_owned(),
            content: "div".into(),
            encoding_lossy: false,
            language_id: "html".into(),
            tier: FileSizeTier::Normal,
            byte_size: 3,
            line_count: 1,
            modified_ms: 0.0,
            read_only: false,
            editor_config: EditorConfigOptions::default(),
        };
        let saved = fixture.store.save_snapshot(fixture.document).unwrap();
        let tab = fixture
            .store
            .views()
            .get(fixture.view)
            .unwrap()
            .key
            .tab
            .clone();
        fixture
            .store
            .convert_untitled_save(saved, path.clone(), file.clone(), tab)
            .unwrap();
        fixture.frame(Vec::new(), &[Command::Trigger]);
        let request = fixture
            .state
            .request(&fixture.store, fixture.view)
            .unwrap()
            .clone();
        assert!(!emmet_items(&fixture).is_empty());
        let snapshot = fixture
            .store
            .documents()
            .snapshot(fixture.document)
            .unwrap();
        fixture
            .store
            .observe_file(
                fixture.document,
                &path,
                OpenedFile {
                    tier,
                    read_only,
                    ..file
                },
            )
            .unwrap();
        assert_eq!(
            fixture
                .store
                .documents()
                .snapshot(fixture.document)
                .unwrap()
                .revision,
            snapshot.revision
        );
        fixture.frame(Vec::new(), &[]);
        assert!(request.is_cancelled());
        assert!(emmet_items(&fixture).is_empty());
        fixture.frame(Vec::new(), &[Command::Trigger]);
        assert_eq!(
            !emmet_items(&fixture).is_empty(),
            tier == FileSizeTier::Large && !read_only
        );
        assert_eq!(fixture.text(fixture.document), "div");
    }
}

#[test]
fn native_emmet는_실제_lsp_사용자snippet과_합치고_ime시작에서_무수락_회수한다() {
    let files = Arc::from([SnippetFile {
        file_name: "html.json".into(),
        snippets: BTreeMap::from([(
            "Custom".into(),
            SnippetEntry {
                prefix: SnippetStringOrList::Single("div-custom".into()),
                body: SnippetStringOrList::Single("custom".into()),
                description: None,
                scope: None,
            },
        )]),
    }]);
    let mut fixture = Fixture::with_language("div", 3, files, "html");
    let identity = crate::editor_symbols::ProviderIdentity {
        owner: crate::diagnostics::Owner::new(),
        generation: 1,
        capability_revision: 0,
    };
    let providers = std::collections::HashSet::from([identity]);
    let request = fixture
        .state
        .begin(
            &fixture.store,
            crate::editor_completion::Context {
                project: fixture.project.clone(),
                source: fixture.view,
                owner: fixture.owner,
                word: 0..3,
                viewport: egui::ViewportId::ROOT,
                automatic: false,
                trigger: None,
            },
            providers.clone(),
        )
        .unwrap();
    let item = Candidate::new(
        &request.snapshot,
        request.position,
        request.word,
        CompletionItem {
            label: "div-lsp".into(),
            kind: Some(CompletionItemKind::PROPERTY),
            ..Default::default()
        },
    )
    .unwrap();
    fixture
        .state
        .accept(
            &fixture.store,
            &request,
            providers,
            Ok(crate::editor_completion::Response {
                groups: vec![crate::editor_completion::Group {
                    provider: identity,
                    ordinal: 0,
                    candidates: Candidates {
                        items: vec![item],
                        is_incomplete: false,
                    },
                }],
            }),
        )
        .unwrap();
    fixture.state.supply(
        &fixture.store,
        &request,
        &fixture.files,
        &fixture.services.tasks,
        Arc::new(|| {}),
    );
    fixture.frame(Vec::new(), &[]);
    fixture.frame(Vec::new(), &[]);
    let items = fixture
        .state
        .candidates(&fixture.store, fixture.view)
        .unwrap()
        .into_iter()
        .map(|candidate| candidate.item.label.as_str())
        .collect::<Vec<_>>();
    assert!(items.contains(&"div"));
    assert!(items.contains(&"div-custom"));
    assert!(items.contains(&"div-lsp"));
    fixture.frame(
        vec![Event::Ime(egui::ImeEvent::Preedit {
            text: "한".into(),
            active_range_chars: None,
        })],
        &[],
    );
    assert!(emmet_items(&fixture).is_empty());
    assert!(request.is_cancelled());
    assert_eq!(fixture.text(fixture.document), "div");
}
