use egui::{Color32, Event, FontId};
use serde_json::json;
use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, TabId};
use taide_model::locale::ResolvedLocale;
use taide_model::theme::ResolvedTheme;
use taide_native_editor::document::DocumentSnapshot;
use taide_native_editor::editing::type_text;
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::view::{Selection, SelectionSet, ViewId, ViewKey};
use taide_native_ui::conflict_banner::BannerAppearance;
use taide_native_ui::editor_surface::{EditorAppearance, EditorPresentation, NativeEditor};
use taide_remote_web::ResponsePayload;
use taide_remote_web::files::{FileSurface, FileViews};
use taide_remote_web::remote_editor::HighlightedDocument;

const PATH: &str = "/synthetic/root/a.ts";
const OPEN_SEQ: u32 = 800;
const FONT_SIZE: f32 = 13.0;
const LINE_HEIGHT: f32 = 20.0;
const PADDING: f32 = 8.0;
const SURFACE_WIDTH: f32 = 900.0;
const SURFACE_HEIGHT: f32 = 500.0;
const LONG_LINES: usize = 200;
const EDITED_LINE: usize = 100;
const MAX_RETOKENIZED_AFTER_LINE_EDIT: usize = 2;
const LARGE_DOCUMENT_BYTES: usize = 64 * 1024;

fn limits() -> EditorLimits {
    EditorLimits {
        max_documents: 2,
        max_views: 2,
        max_undo_groups: 4,
        max_document_bytes: 4096,
    }
}

fn large_limits() -> EditorLimits {
    EditorLimits {
        max_documents: 2,
        max_views: 2,
        max_undo_groups: 4,
        max_document_bytes: LARGE_DOCUMENT_BYTES,
    }
}

fn typescript(content: &str) -> OpenedFile {
    OpenedFile {
        path: PATH.into(),
        content: content.into(),
        language_id: "typescript".into(),
        byte_size: content.len().try_into().unwrap(),
        line_count: content.lines().count().try_into().unwrap(),
        tier: FileSizeTier::Normal,
        read_only: false,
        encoding_lossy: false,
        modified_ms: 1.0,
        editor_config: EditorConfigOptions::default(),
    }
}

fn snapshot(store: &EditorStore, view: ViewId) -> DocumentSnapshot {
    let document = store.views().get(view).unwrap().document;
    store.documents().snapshot(document).unwrap()
}

fn native_editor() -> NativeEditor {
    NativeEditor {
        appearance: EditorAppearance {
            font: FontId::monospace(FONT_SIZE),
            line_height: LINE_HEIGHT,
            horizontal_padding: PADDING,
            background: Color32::BLACK,
            foreground: Color32::WHITE,
            muted: Color32::GRAY,
            selection: Color32::BLUE,
            cursor: Color32::WHITE,
            current_line: Color32::BLACK,
            line_numbers: true,
            indent: "  ".into(),
        },
    }
}

fn surface_frame(
    context: &egui::Context,
    views: &mut FileViews,
    key: &ViewKey,
    highlighted: &mut HighlightedDocument,
    events: Vec<Event>,
) {
    let editor = native_editor();
    let locale: ResolvedLocale =
        serde_json::from_value(json!({"id":"ko","name":"synthetic","messages":{}})).unwrap();
    let banner = BannerAppearance {
        error: Color32::RED,
        warning: Color32::YELLOW,
    };
    let presentation = EditorPresentation::default();
    let mut output = context.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(SURFACE_WIDTH, SURFACE_HEIGHT),
            )),
            events,
            ..Default::default()
        },
        |ui| {
            views
                .show_surface(
                    ui,
                    key,
                    FileSurface {
                        editor: &editor,
                        presentation: &presentation,
                        tokens: Some(&mut *highlighted),
                        completion: None,
                        locations: None,
                        location_keymap: None,
                        fold_controls: None,
                        save_cleanup: None,
                        locale: &locale,
                        banner: &banner,
                    },
                    true,
                )
                .unwrap();
        },
    );
    output.textures_delta.clear();
}

#[test]
fn 편집한_프레임의_토큰은_같은_프레임에서_새_revision을_따라간다() {
    let mut views = FileViews::new(limits()).unwrap();
    let key = ViewKey {
        window: "remote".into(),
        pane: PaneId::new(),
        tab: TabId::new(),
    };
    views.bind(key.clone(), PATH).unwrap();
    views.read_sent(PATH.into(), OPEN_SEQ);
    assert!(views.response(
        OPEN_SEQ,
        &Ok(ResponsePayload::Json(
            serde_json::to_value(typescript("const a = 1;\n")).unwrap()
        ))
    ));
    let view = views.view(&key).unwrap();
    let mut highlighted =
        HighlightedDocument::build(&snapshot(views.store(), view), &theme()).unwrap();
    let context = egui::Context::default();
    surface_frame(&context, &mut views, &key, &mut highlighted, Vec::new());
    let before = snapshot(views.store(), view).revision;
    surface_frame(
        &context,
        &mut views,
        &key,
        &mut highlighted,
        vec![Event::Text("x".into())],
    );
    let after = snapshot(views.store(), view);
    assert_ne!(after.revision, before);
    let frame = highlighted.frame();
    assert_eq!(frame.revision, after.revision);
    assert_eq!(frame.lines.line_count(), after.rope.len_lines());
}

#[test]
fn 편집_추적은_토크나이저를_다시_만들지_않고_바뀐_줄만_다시_토큰화한다() {
    let mut store = EditorStore::new(large_limits()).unwrap();
    let source = "const a = \"x\";\n".repeat(LONG_LINES);
    let document = store
        .open_untitled(TabId::new(), &source, "typescript".into())
        .unwrap();
    let view = store
        .attach_view(
            ViewKey {
                window: "remote".into(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            document,
        )
        .unwrap();
    let mut highlighted =
        HighlightedDocument::build(&store.documents().snapshot(document).unwrap(), &theme())
            .unwrap();
    let line_start = store
        .documents()
        .snapshot(document)
        .unwrap()
        .rope
        .line_to_byte(EDITED_LINE);
    store
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: line_start,
                    head: line_start,
                }],
            },
            Default::default(),
            Vec::new(),
        )
        .unwrap();
    type_text(&mut store, view, "let ").unwrap();
    let retokenized = highlighted.follow(&store);
    let edited = store.documents().snapshot(document).unwrap();
    assert!(
        (1..=MAX_RETOKENIZED_AFTER_LINE_EDIT).contains(&retokenized),
        "{retokenized}"
    );
    let fresh = HighlightedDocument::build(&edited, &theme()).unwrap();
    let (incremental, full) = (highlighted.frame(), fresh.frame());
    assert_eq!(incremental.revision, edited.revision);
    for line in 0..edited.rope.len_lines() {
        let styles = |frame: &taide_native_ui::editor_surface::EditorTokens<'_>| {
            frame
                .lines
                .spans(line)
                .chunks(2)
                .map(|span| (span[0], frame.styles.style(span[1]).foreground))
                .collect::<Vec<_>>()
        };
        assert_eq!(styles(&incremental), styles(&full), "line {line}");
    }
}

fn theme() -> ResolvedTheme {
    serde_json::from_value(json!({
        "id": "d3-test",
        "name": "d3-test",
        "type": "dark",
        "colors": { "editor.foreground": "#d4d4d4", "editor.background": "#1e1e1e" },
        "syntax": {},
        "terminal": {},
        "tokenColors": [
            { "scope": ["keyword", "storage"], "settings": { "foreground": "#569cd6" } },
            { "scope": ["string"], "settings": { "foreground": "#ce9178" } }
        ]
    }))
    .unwrap()
}

#[test]
fn syntax_highlighter는_데스크톱_테마의_키워드_색으로_토큰을_만든다() {
    let mut store = EditorStore::new(limits()).unwrap();
    let document = store
        .open_untitled(TabId::new(), "fn main() {}", "rust".into())
        .unwrap();
    let snapshot = store.documents().snapshot(document).unwrap();
    let highlighted = HighlightedDocument::build(&snapshot, &theme()).expect("rust tokens");
    let frame = highlighted.frame();
    assert_eq!(frame.revision, snapshot.revision);
    let spans = frame.lines.spans(0);
    assert!(!spans.is_empty());
    let keyword = [0x56, 0x9c, 0xd6, 0xff];
    assert!(
        spans
            .chunks(2)
            .any(|span| frame.styles.style(span[1]).foreground == keyword)
    );
}

#[test]
fn syntax_highlighter는_모르는_언어를_토큰화하지_않는다() {
    let mut store = EditorStore::new(limits()).unwrap();
    let document = store
        .open_untitled(TabId::new(), "text", "not-a-language".into())
        .unwrap();
    let snapshot = store.documents().snapshot(document).unwrap();
    assert!(HighlightedDocument::build(&snapshot, &theme()).is_none());
}
