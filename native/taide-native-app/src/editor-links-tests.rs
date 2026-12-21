use std::path::PathBuf;

use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::store::EditorLimits;

use super::*;

const DEADLINE: Duration = Duration::from_secs(10);
const DOCUMENT_LIMIT: usize = 1;
const HISTORY_LIMIT: usize = 8;
const BYTE_LIMIT: usize = 1024 * 1024;
const WINDOW: &str = "links-test";
const LOCAL_LINK: &str = "<a href=\"#top\" id=\"top\">x</a>";
const LOCAL_REFERENCE: Range<usize> = 9..13;
const ID_POSITION: &str = "#1,19";
const SAVED_PATH: &str = "/synthetic/page.html";
const COLORS: (Color32, Color32) = (Color32::WHITE, Color32::BLUE);

#[tokio::test]
async fn 저장으로_html이_된_문서는_편집없이_곧바로_html_링크를_합친다() {
    let mut store = EditorStore::new(EditorLimits {
        max_documents: DOCUMENT_LIMIT,
        max_views: DOCUMENT_LIMIT,
        max_undo_groups: HISTORY_LIMIT,
        max_document_bytes: BYTE_LIMIT,
    })
    .unwrap();
    let tab = TabId::new();
    let document = store
        .open_untitled(tab.clone(), LOCAL_LINK, "plaintext".into())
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
    let tasks = TaskSupervisor::new(tokio::runtime::Handle::current());
    let context = egui::Context::default();
    let mut state = State::default();
    let now = Instant::now();
    assert!(
        state
            .display(
                &store,
                view,
                None,
                COLORS,
                Runtime {
                    tasks: &tasks,
                    context: &context,
                },
                now,
            )
            .is_none()
    );
    assert_eq!(state.links(document), Some(Vec::new()));

    let save = store.save_snapshot(document).unwrap();
    store
        .convert_untitled_save(
            save,
            PathBuf::from(SAVED_PATH),
            OpenedFile {
                path: SAVED_PATH.into(),
                content: LOCAL_LINK.into(),
                encoding_lossy: false,
                language_id: "html".into(),
                tier: FileSizeTier::Normal,
                byte_size: LOCAL_LINK.len().try_into().unwrap(),
                line_count: 1,
                modified_ms: 0.0,
                read_only: false,
                editor_config: EditorConfigOptions::default(),
            },
            TabId::new(),
        )
        .unwrap();
    assert_eq!(store.documents().snapshot(document).unwrap().revision, 0);
    let found = tokio::time::timeout(DEADLINE, async {
        loop {
            state.display(
                &store,
                view,
                None,
                COLORS,
                Runtime {
                    tasks: &tasks,
                    context: &context,
                },
                now,
            );
            if let Some(links) = state.links(document)
                && !links.is_empty()
            {
                return links;
            }
            crate::idle_step::idle_async(&context).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(
        found,
        [(
            LOCAL_REFERENCE,
            Some(format!("file://{SAVED_PATH}{ID_POSITION}"))
        )]
    );
    drop(state);
    tokio::time::timeout(DEADLINE, async {
        while tasks.tracked_count() != 0 {
            crate::idle_step::idle_async(&context).await;
        }
    })
    .await
    .unwrap();
}
