use std::path::PathBuf;
use std::sync::atomic::AtomicBool;

use taide_model::file::{EditorConfigOptions, OpenedFile};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::change_journal::MAX_JOURNAL_ENTRIES;
use taide_native_editor::store::EditorLimits;
use taide_native_editor::view::ViewKey;

use super::*;

const BYTE_LIMIT: usize = 1024 * 1024;
const HISTORY_LIMIT: usize = 8;
const OVER_LIMIT: usize = DECORATOR_LIMIT + 1;
const DEADLINE: Duration = Duration::from_secs(10);
const DOCUMENT_LIMIT: usize = 2;
const WINDOW: &str = "color-test";
const CSS_TEXT: &str = "a { color: #ff0000 }";
const COLOR: Range<usize> = 11..18;
const PREFIX: &str = "b ";
const SAVED_PATH: &str = "/synthetic/colors.txt";
const SAVED_LANGUAGE: &str = "plaintext";

fn attached(text: &str, language: &str) -> (EditorStore, DocumentId, ViewId) {
    let mut store = EditorStore::new(EditorLimits {
        max_documents: DOCUMENT_LIMIT,
        max_views: DOCUMENT_LIMIT,
        max_undo_groups: HISTORY_LIMIT,
        max_document_bytes: BYTE_LIMIT,
    })
    .unwrap();
    let tab = TabId::new();
    let document = store
        .open_untitled(tab.clone(), text, language.into())
        .unwrap();
    let view = store
        .attach_view(
            ViewKey {
                window: WINDOW.into(),
                pane: PaneId::new(),
                tab,
            },
            document,
        )
        .unwrap();
    (store, document, view)
}

fn insert(store: &mut EditorStore, document: DocumentId, text: &str) {
    let revision = store.documents().snapshot(document).unwrap().revision;
    store
        .apply(
            document,
            Transaction {
                revision,
                edits: vec![Edit {
                    bytes: 0..0,
                    text: text.into(),
                }],
                group: UndoGroup(revision),
                origin: None,
                selection_after: None,
            },
        )
        .unwrap();
}

fn waiting(
    state: &mut State,
    document: DocumentId,
    owner: (Provider, &str),
    revision: u64,
) -> (oneshot::Sender<ComputeResult>, Arc<AtomicBool>) {
    let (sender, receiver) = oneshot::channel();
    let cancelled = Arc::new(AtomicBool::new(false));
    state.entries.insert(
        document,
        Entry {
            owner: (owner.0, owner.1.into()),
            observed_revision: revision,
            due: None,
            pending: Some(Pending {
                revision,
                cancelled: cancelled.clone(),
                receiver,
            }),
            computed: None,
        },
    );
    (sender, cancelled)
}

fn color_bytes(decorations: &ColorDecorations) -> Vec<Range<usize>> {
    decorations
        .layer
        .items()
        .iter()
        .map(|item| item.bytes.clone())
        .collect()
}

async fn settled(
    state: &mut State,
    store: &EditorStore,
    view: ViewId,
    tasks: &TaskSupervisor,
    now: Instant,
) -> ColorDecorations {
    let context = egui::Context::default();
    let document = store.views().get(view).unwrap().document;
    let revision = store.documents().snapshot(document).unwrap().revision;
    tokio::time::timeout(DEADLINE, async {
        loop {
            let found = state.decorations(store, view, tasks, &context, now);
            if let Some(found) = found
                && found.layer.revision() == revision
                && state.entries[&document].pending.is_none()
            {
                return found;
            }
            crate::idle_step::idle_async(&context).await;
        }
    })
    .await
    .unwrap()
}

#[tokio::test]
async fn 문서_색은_처음_곧바로_계산하고_편집은_추적하며_첫_편집_1초_뒤와_journal이_밀리면_곧바로_다시_계산한다()
 {
    let (mut store, document, view) = attached(CSS_TEXT, "css");
    let tasks = TaskSupervisor::new(tokio::runtime::Handle::current());
    let context = egui::Context::default();
    let mut state = State::default();
    let now = Instant::now();
    assert!(
        state
            .decorations(&store, view, &tasks, &context, now)
            .is_none()
    );
    assert!(state.entries[&document].pending.is_some());
    assert_eq!(state.entries[&document].due, None);
    let first = settled(&mut state, &store, view, &tasks, now).await;
    assert_eq!(
        (first.layer.revision(), color_bytes(&first)),
        (0, vec![COLOR])
    );

    insert(&mut store, document, PREFIX);
    let tracked = state
        .decorations(&store, view, &tasks, &context, now)
        .unwrap();
    let shifted = COLOR.start + PREFIX.len()..COLOR.end + PREFIX.len();
    assert_eq!(
        (tracked.layer.revision(), color_bytes(&tracked)),
        (1, vec![shifted])
    );
    assert_eq!(state.entries[&document].due, Some(now + RECOMPUTE_DELAY));
    insert(&mut store, document, PREFIX);
    state.decorations(&store, view, &tasks, &context, now + RECOMPUTE_DELAY / 2);
    assert_eq!(state.entries[&document].due, Some(now + RECOMPUTE_DELAY));
    assert!(state.entries[&document].pending.is_none());
    let due = now + RECOMPUTE_DELAY;
    state.decorations(&store, view, &tasks, &context, due);
    assert_eq!(
        state.entries[&document]
            .pending
            .as_ref()
            .map(|pending| pending.revision),
        Some(2)
    );
    assert_eq!(
        settled(&mut state, &store, view, &tasks, due)
            .await
            .layer
            .revision(),
        2
    );

    for _ in 0..=MAX_JOURNAL_ENTRIES {
        insert(&mut store, document, PREFIX);
    }
    let lagged_revision = store.documents().snapshot(document).unwrap().revision;
    assert!(
        state
            .decorations(&store, view, &tasks, &context, due)
            .is_none()
    );
    let entry = &state.entries[&document];
    assert!(entry.computed.is_none());
    assert_eq!(entry.due, None);
    assert_eq!(
        entry.pending.as_ref().map(|pending| pending.revision),
        Some(lagged_revision)
    );
    let recomputed = settled(&mut state, &store, view, &tasks, due).await;
    assert_eq!(recomputed.layer.revision(), lagged_revision);
    assert_eq!(color_bytes(&recomputed).len(), 1);
}

#[tokio::test]
async fn 새_계산은_이전_응답을_버리고_저장으로_언어가_바뀌면_곧바로_새_공급자로_계산하며_닫힌_문서의_계산을_회수한다()
 {
    let (mut store, document, view) = attached(CSS_TEXT, "css");
    let tasks = TaskSupervisor::new(tokio::runtime::Handle::current());
    let context = egui::Context::default();
    let mut state = State::default();
    let now = Instant::now();

    let (stale, stale_cancelled) = waiting(&mut state, document, (Provider::Css, "css"), 0);
    insert(&mut store, document, PREFIX);
    state.decorations(&store, view, &tasks, &context, now);
    assert!(!stale_cancelled.load(Ordering::Acquire));
    assert_eq!(state.entries[&document].due, Some(now + RECOMPUTE_DELAY));
    let due = now + RECOMPUTE_DELAY;
    state.decorations(&store, view, &tasks, &context, due);
    assert!(stale_cancelled.load(Ordering::Acquire));
    assert!(stale.is_closed());
    let fresh = settled(&mut state, &store, view, &tasks, due).await;
    assert_eq!(fresh.layer.revision(), 1);
    assert_eq!(
        state.entries[&document].computed.as_ref().unwrap().provider,
        Provider::Css
    );

    let (css_answer, css_cancelled) = waiting(&mut state, document, (Provider::Css, "css"), 1);
    let save = store.save_snapshot(document).unwrap();
    let content = save.rope().to_string();
    store
        .convert_untitled_save(
            save,
            PathBuf::from(SAVED_PATH),
            OpenedFile {
                path: SAVED_PATH.into(),
                byte_size: content.len().try_into().unwrap(),
                content,
                encoding_lossy: false,
                language_id: SAVED_LANGUAGE.into(),
                tier: FileSizeTier::Normal,
                line_count: 1,
                modified_ms: 0.0,
                read_only: false,
                editor_config: EditorConfigOptions::default(),
            },
            TabId::new(),
        )
        .unwrap();
    assert_eq!(store.documents().snapshot(document).unwrap().revision, 1);
    state.decorations(&store, view, &tasks, &context, due);
    assert!(css_cancelled.load(Ordering::Acquire));
    assert!(css_answer.is_closed());
    assert_eq!(
        state.entries[&document].owner,
        (Provider::Default, SAVED_LANGUAGE.to_owned())
    );
    settled(&mut state, &store, view, &tasks, due).await;
    assert_eq!(
        state.entries[&document].computed.as_ref().unwrap().provider,
        Provider::Default
    );

    let (closed_answer, closed_cancelled) =
        waiting(&mut state, document, (Provider::Default, SAVED_LANGUAGE), 1);
    store.detach_view(view).unwrap();
    store.release_document(document).unwrap();
    assert!(
        state
            .decorations(&store, view, &tasks, &context, due)
            .is_none()
    );
    assert!(state.entries.is_empty());
    assert!(closed_cancelled.load(Ordering::Acquire));
    assert!(closed_answer.is_closed());
    tokio::time::timeout(DEADLINE, async {
        while tasks.tracked_count() != 0 {
            crate::idle_step::idle_async(&context).await;
        }
    })
    .await
    .unwrap();
}

fn snapshot(text: &str, language: &str) -> DocumentSnapshot {
    let mut store = EditorStore::new(EditorLimits {
        max_documents: 1,
        max_views: 1,
        max_undo_groups: HISTORY_LIMIT,
        max_document_bytes: BYTE_LIMIT,
    })
    .unwrap();
    let id = store
        .open_untitled(TabId::new(), text, language.into())
        .unwrap();
    store.documents().snapshot(id).unwrap()
}

fn colors(snapshot: &DocumentSnapshot) -> (Provider, Vec<ColorInformation>) {
    compute(
        snapshot,
        provider(snapshot).unwrap(),
        &AtomicBool::new(false),
    )
    .unwrap()
}

#[test]
fn 문서_색_공급자는_css_scss_json_내장이고_그밖의_언어는_기본_공급자다() {
    let css = snapshot("a { color: #f00 } /* #0f0 */", "css");
    let scss = snapshot("$c: red;", "scss");
    let json = snapshot("{\"color\": \"#ff0000\"}", "json");
    let typescript = snapshot("const red = '#ff0000'; rgb(0, 0, 255)", "typescript");
    assert_eq!(
        [&css, &scss, &json, &typescript].map(provider),
        [
            Some(Provider::Css),
            Some(Provider::Css),
            Some(Provider::Json),
            Some(Provider::Default)
        ]
    );
    let (provider, found) = colors(&css);
    let red_hex = 11..15;
    assert_eq!(
        (
            provider,
            found
                .iter()
                .map(|color| color.bytes.clone())
                .collect::<Vec<_>>()
        ),
        (Provider::Css, vec![red_hex])
    );
    assert_eq!(colors(&scss).1.len(), 1);
    assert_eq!(colors(&json), (Provider::Json, Vec::new()));
    let (provider, found) = colors(&typescript);
    let text = typescript.rope.to_string();
    assert_eq!(provider, Provider::Default);
    assert_eq!(
        found
            .iter()
            .map(|color| &text[color.bytes.clone()])
            .collect::<Vec<_>>(),
        ["#ff0000", "rgb(0, 0, 255)"]
    );
}

#[test]
fn 견본은_공급자_순서의_앞_500개만_만들고_위치순으로_정렬한다() {
    let red = DocumentColor {
        red: 1.0,
        green: 0.0,
        blue: 0.0,
        alpha: 0.5,
    };
    let mut found = (0..OVER_LIMIT)
        .map(|index| ColorInformation {
            bytes: index * 10..index * 10 + 4,
            color: red,
        })
        .collect::<Vec<_>>();
    found.swap(0, 1);
    let computed = decorated(3, Provider::Default, found);
    assert_eq!(computed.layer.revision(), 3);
    assert_eq!(computed.layer.items().len(), DECORATOR_LIMIT);
    assert_eq!(computed.colors.len(), DECORATOR_LIMIT);
    assert_eq!(computed.layer.items()[0].bytes, 0..4);
    assert_eq!(
        computed.layer.items().last().unwrap().bytes.start,
        (DECORATOR_LIMIT - 1) * 10
    );
    assert_eq!(
        computed.layer.items()[0].kind,
        DecorationKind::Inline(InlineStyle {
            background: Some([255, 0, 0, 128]),
            ..Default::default()
        })
    );
}

#[test]
fn 색_표현은_공급자별로_css4개_json1개_기본3개다() {
    let color = DocumentColor {
        red: 1.0,
        green: 0.0,
        blue: 0.0,
        alpha: 1.0,
    };
    let labels = |provider| {
        presentations(provider, color)
            .into_iter()
            .map(|presentation| (presentation.label, presentation.text))
            .collect::<Vec<_>>()
    };
    assert_eq!(
        labels(Provider::Css),
        [
            ("rgb(255, 0, 0)".to_owned(), None),
            ("#ff0000".to_owned(), None),
            ("hsl(0, 100%, 50%)".to_owned(), None),
            ("hwb(0 0% 0%)".to_owned(), None),
        ]
    );
    assert_eq!(
        labels(Provider::Json),
        [("#ff0000".to_owned(), Some("\"#ff0000\"".to_owned()))]
    );
    assert_eq!(
        labels(Provider::Default),
        [
            ("rgb(255, 0, 0)".to_owned(), None),
            ("hsl(0, 100%, 50%)".to_owned(), None),
            ("#ff0000".to_owned(), None),
        ]
    );
}
