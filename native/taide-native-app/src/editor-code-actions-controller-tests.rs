use std::path::PathBuf;

use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::diagnostics::{Message, Severity};
use taide_native_editor::store::EditorLimits;
use taide_native_editor::view::ViewKey;

use super::*;

const TEXT: &str = "first\nmethod";
const PROBLEM: std::ops::Range<usize> = 6..12;
const PATH: &str = "/synthetic/source.rs";
const LIMITS: EditorLimits = EditorLimits {
    max_documents: 1,
    max_views: 2,
    max_undo_groups: 1,
    max_document_bytes: 4096,
};

struct Fixture {
    store: EditorStore,
    views: [ViewId; 2],
    marker: Marker,
    providers: HashSet<ProviderIdentity>,
    controller: Controller,
}

impl Fixture {
    fn new() -> Self {
        let mut store = EditorStore::new(LIMITS).unwrap();
        let document = store
            .open_file(
                PathBuf::from(PATH),
                OpenedFile {
                    path: PATH.into(),
                    content: TEXT.into(),
                    encoding_lossy: false,
                    language_id: "rust".into(),
                    tier: FileSizeTier::Normal,
                    byte_size: TEXT.len().try_into().unwrap(),
                    line_count: 2,
                    modified_ms: 0.0,
                    read_only: false,
                    editor_config: EditorConfigOptions::default(),
                },
            )
            .unwrap();
        let views = [(); 2].map(|()| {
            store
                .attach_view(
                    ViewKey {
                        window: "synthetic".into(),
                        pane: PaneId::new(),
                        tab: TabId::new(),
                    },
                    document,
                )
                .unwrap()
        });
        Self {
            store,
            views,
            marker: Marker {
                bytes: PROBLEM,
                message: std::sync::Arc::new(Message {
                    severity: Severity::Error,
                    text: "broken".into(),
                    source: None,
                    code: None,
                }),
            },
            providers: HashSet::from([ProviderIdentity {
                owner: crate::diagnostics::Owner::new(),
                generation: 1,
                capability_revision: 0,
            }]),
            controller: Controller::default(),
        }
    }

    fn hover(&mut self) -> oneshot::Sender<Result<Vec<Candidate>, Failure>> {
        let mut state = State::default();
        let request = state
            .begin_marker(
                &self.store,
                ProjectId::new(),
                [self.views[0]; 2],
                self.providers.clone(),
                self.marker.bytes.clone(),
            )
            .unwrap()
            .unwrap();
        let (send, receive) = oneshot::channel();
        self.controller.hovered = Some(Hovered {
            marker: self.marker.clone(),
            request,
            state,
            receive: Some(Receive::Sessions(receive)),
        });
        send
    }

    fn poll(&mut self) {
        let providers = self.providers.clone();
        self.controller.poll_hovered(&self.store, |_| providers);
    }

    fn known(&mut self) -> QuickFixes {
        self.controller
            .known_fixes(&self.store, self.views[0], &self.marker)
    }

    fn is_answered_for(&self, view: ViewId) -> bool {
        self.controller
            .hovered
            .as_ref()
            .is_some_and(|hovered| hovered.answers(&self.store, [view; 2], &self.marker))
    }
}

#[test]
fn 수정_요청이_실패한_문제는_같은_호버_동안_다시_묻지_않고_오류_알림도_띄우지_않는다() {
    for failure in [
        Some(Failure::MalformedResponse),
        Some(Failure::Cancelled),
        None,
    ] {
        let mut fixture = Fixture::new();
        let send = fixture.hover();
        match failure.clone() {
            Some(failure) => assert!(send.send(Err(failure)).is_ok()),
            None => drop(send),
        }
        assert_eq!(fixture.known(), QuickFixes::Checking);
        fixture.poll();
        fixture.poll();
        assert!(fixture.is_answered_for(fixture.views[0]), "{failure:?}");
        assert_eq!(fixture.known(), QuickFixes::Unavailable, "{failure:?}");
        assert!(fixture.controller.error.is_none(), "{failure:?}");
    }
}

#[test]
fn 한_칸에서_찾은_수정은_같은_문서를_보이는_다른_칸의_답이_아니다() {
    let mut fixture = Fixture::new();
    let send = fixture.hover();
    assert!(send.send(Ok(Vec::new())).is_ok());
    fixture.poll();
    assert!(fixture.is_answered_for(fixture.views[0]));
    assert!(!fixture.is_answered_for(fixture.views[1]));
}

#[test]
fn 호버를_닫으면_찾은_수정을_버리고_수정이_없던_문제는_다시_찾는_동안에도_없다고_한다() {
    let mut fixture = Fixture::new();
    let send = fixture.hover();
    assert!(send.send(Ok(Vec::new())).is_ok());
    fixture.poll();
    fixture.controller.close_hover(fixture.views[1]);
    assert!(fixture.is_answered_for(fixture.views[0]));
    fixture.controller.close_hover(fixture.views[0]);
    assert!(!fixture.is_answered_for(fixture.views[0]));
    let again = fixture.hover();
    assert_eq!(fixture.known(), QuickFixes::Unavailable);
    let problem = fixture.marker.clone();
    fixture.marker.bytes = 0..problem.bytes.end;
    assert_eq!(fixture.known(), QuickFixes::Checking);
    fixture.marker = problem;
    assert_eq!(fixture.known(), QuickFixes::Checking);
    drop(again);
}
