use super::*;
use crate::editor_semantic_tokens::{Data, Providers, Request, Response, State, Styles};
use crate::editor_symbols::ProviderIdentity;
use std::time::Instant;
use taide_native_editor::document::{Edit, UndoGroup};
use taide_native_editor::line_tokens::TokenStyle;
use taide_native_editor::semantic_tokens::{TARGET_COUNT, Target};
use taide_native_editor::store::{EditorStore, Transaction};
use taide_native_editor::syntax::TokenKind;
use tokio::sync::Notify;

const DEADLINE: Duration = Duration::from_secs(10);
const REQUEST_DELAY: Duration = Duration::from_millis(300);
const TEXT: &str = "fn main() {\n    let value = 1;\n}";
const INSERTED: &str = "    value;\n";
const INSERTED_AT: usize = 31;

fn styles() -> Option<Styles> {
    let plain = TokenStyle {
        foreground: [u8::MAX; 4],
        is_italic: false,
        is_bold: false,
        is_underlined: false,
        is_struck_through: false,
        kind: TokenKind::Other,
    };
    Some((1, Arc::new([plain; TARGET_COUNT])))
}

async fn ready(
    bridge: &mut LspBridge,
    signal: &Notify,
    project: &ProjectId,
    snapshot: &DocumentSnapshot,
) -> HashSet<ProviderIdentity> {
    loop {
        while let Some(reply) = bridge.poll() {
            if let Reply::Failed { error, .. } = reply {
                panic!("{error}");
            }
        }
        let providers = bridge.ready_semantic_token_providers(project, snapshot);
        if !providers.is_empty() {
            return providers;
        }
        signal.notified().await;
    }
}

fn requested(
    state: &mut State,
    store: &EditorStore,
    bridge: &LspBridge,
    project: &ProjectId,
    document: DocumentId,
    now: Instant,
) -> Vec<Request> {
    state.attach(document, project);
    state
        .tick(
            store,
            true,
            styles(),
            |project, snapshot| Providers {
                all: bridge.semantic_token_providers(project, snapshot),
                ready: bridge.ready_semantic_token_providers(project, snapshot),
            },
            now,
        )
        .0
}

async fn response(
    bridge: &mut LspBridge,
    signal: &Notify,
    request: &Request,
) -> (
    Option<(ProjectId, ProviderIdentity)>,
    Result<Response, Failure>,
) {
    let mut refreshed = None;
    loop {
        while let Some(reply) = bridge.poll() {
            match reply {
                Reply::Failed { error, .. } => panic!("{error}"),
                Reply::SemanticTokensRefresh { project, provider } => {
                    refreshed = Some((project, provider));
                }
                Reply::SemanticTokens {
                    request: returned,
                    result,
                } if returned.serial == request.serial => return (refreshed, result),
                _ => {}
            }
        }
        signal.notified().await;
    }
}

async fn refreshed(bridge: &mut LspBridge, signal: &Notify) -> (ProjectId, ProviderIdentity) {
    loop {
        while let Some(reply) = bridge.poll() {
            match reply {
                Reply::Failed { error, .. } => panic!("{error}"),
                Reply::SemanticTokensRefresh { project, provider } => return (project, provider),
                _ => {}
            }
        }
        signal.notified().await;
    }
}

fn targets(state: &State, document: DocumentId) -> Vec<(std::ops::Range<usize>, Target)> {
    state
        .layer(document)
        .unwrap()
        .tokens()
        .iter()
        .map(|token| (token.bytes.clone(), token.target))
        .collect()
}

struct Opened {
    fixture: document_symbol_tests::Fixture,
    project: ProjectId,
    store: EditorStore,
    document: DocumentId,
    bridge: LspBridge,
    signal: Arc<Notify>,
}

fn open(mode: &str) -> Opened {
    let (fixture, project, mut store, original, bin) = document_symbol_tests::fixture(mode);
    let original = store.documents().snapshot(original).unwrap();
    let DocumentKey::File(path) = &original.key else {
        panic!("file fixture");
    };
    let path = path.parent().unwrap().join("semantic.rs");
    std::fs::write(&path, TEXT).unwrap();
    let document = store
        .open_file(
            path.clone(),
            taide_file::service::open_file(&path, &[], false).unwrap(),
        )
        .unwrap();
    let signal = Arc::new(Notify::new());
    let repaint = signal.clone();
    let mut bridge = LspBridge::connect(
        fixture.services.clone(),
        bin,
        Arc::new(move || repaint.notify_one()),
    )
    .unwrap();
    bridge
        .sync(
            project.clone(),
            store.documents().snapshot(document).unwrap(),
        )
        .unwrap();
    Opened {
        fixture,
        project,
        store,
        document,
        bridge,
        signal,
    }
}

fn insert(store: &mut EditorStore, document: DocumentId) -> DocumentSnapshot {
    let revision = store.documents().snapshot(document).unwrap().revision;
    store
        .apply_separate(
            document,
            Transaction {
                revision,
                edits: vec![Edit {
                    bytes: INSERTED_AT..INSERTED_AT,
                    text: INSERTED.into(),
                }],
                group: UndoGroup(revision),
                origin: None,
                selection_after: None,
            },
        )
        .unwrap();
    store.documents().snapshot(document).unwrap()
}

#[tokio::test]
async fn 실제_child는_첫_요청을_full로_다음_요청을_resultid_delta로_보내고_미광고면_full만_보낸다()
{
    for mode in [
        "--native-semantic-tokens",
        "--native-semantic-tokens-full-only",
    ] {
        tokio::time::timeout(DEADLINE, async {
            let Opened {
                fixture,
                project,
                mut store,
                document,
                mut bridge,
                signal,
            } = open(mode);
            let snapshot = store.documents().snapshot(document).unwrap();
            let providers = ready(&mut bridge, &signal, &project, &snapshot).await;
            let mut state = State::default();
            let now = Instant::now();
            let [request] = requested(&mut state, &store, &bridge, &project, document, now)
                .try_into()
                .unwrap_or_else(|_| panic!("{mode}: one immediate request"));
            assert!(request.previous.is_none());
            bridge.semantic_tokens(request.clone()).unwrap();
            let (_, result) = response(&mut bridge, &signal, &request).await;
            let result = result.unwrap();
            let [(provider, Ok(Some(payload)))] = result.results.as_slice() else {
                panic!("{mode}: one provider payload");
            };
            assert!(providers.contains(provider));
            assert_eq!(payload.result_id.as_deref(), Some("full-1"));
            assert!(matches!(payload.data, Data::Full(_)));
            assert_eq!(
                payload.legend,
                [Some(Target::Function), Some(Target::Variable), None]
            );
            assert!(state.accept(&store, &request, Ok(result), now));
            assert_eq!(
                targets(&state, document),
                [(3..7, Target::Function), (20..25, Target::Variable)]
            );
            let edited = insert(&mut store, document);
            bridge.sync(project.clone(), edited.clone()).unwrap();
            ready(&mut bridge, &signal, &project, &edited).await;
            assert!(
                requested(&mut state, &store, &bridge, &project, document, now).is_empty(),
                "{mode}: content changes wait for the request delay"
            );
            let [request] = requested(
                &mut state,
                &store,
                &bridge,
                &project,
                document,
                now + REQUEST_DELAY,
            )
            .try_into()
            .unwrap_or_else(|_| panic!("{mode}: one delayed request"));
            assert_eq!(
                request.previous.as_ref().map(|(_, id)| id.as_str()),
                Some("full-1")
            );
            bridge.semantic_tokens(request.clone()).unwrap();
            let (_, result) = response(&mut bridge, &signal, &request).await;
            let result = result.unwrap();
            let [(_, Ok(Some(payload)))] = result.results.as_slice() else {
                panic!("{mode}: one provider payload after edit");
            };
            if mode == "--native-semantic-tokens" {
                assert_eq!(payload.result_id.as_deref(), Some("delta-2"));
                assert!(matches!(payload.data, Data::Delta(_)));
            } else {
                assert_eq!(payload.result_id.as_deref(), Some("full-2"));
                assert!(matches!(payload.data, Data::Full(_)));
            }
            assert!(state.accept(&store, &request, Ok(result), now));
            assert_eq!(
                targets(&state, document),
                [
                    (3..7, Target::Function),
                    (20..25, Target::Variable),
                    (35..40, Target::Variable)
                ]
            );
            assert_eq!(&edited.rope.to_string()[35..40], "value");
            bridge.disconnect().await.unwrap();
            fixture.services.tasks.shutdown().await;
            assert_eq!(fixture.services.tasks.tracked_count(), 0);
        })
        .await
        .unwrap_or_else(|_| panic!("{mode}: deadline"));
    }
}

#[tokio::test]
async fn 실제_child의_null은_색을_비우고_오류는_기존_층을_지키며_끄면_진행_요청을_취소한다() {
    for mode in [
        "--native-semantic-tokens-null",
        "--native-semantic-tokens-error",
    ] {
        tokio::time::timeout(DEADLINE, async {
            let Opened {
                fixture,
                project,
                store,
                document,
                mut bridge,
                signal,
            } = open(mode);
            let snapshot = store.documents().snapshot(document).unwrap();
            ready(&mut bridge, &signal, &project, &snapshot).await;
            let mut state = State::default();
            let now = Instant::now();
            let [request] = requested(&mut state, &store, &bridge, &project, document, now)
                .try_into()
                .unwrap_or_else(|_| panic!("{mode}: one request"));
            bridge.semantic_tokens(request.clone()).unwrap();
            let (_, result) = response(&mut bridge, &signal, &request).await;
            let result = result.unwrap();
            let [(_, outcome)] = result.results.as_slice() else {
                panic!("{mode}: one provider");
            };
            assert_eq!(
                outcome.as_ref().is_ok_and(Option::is_none),
                mode.ends_with("null")
            );
            assert_eq!(outcome.is_err(), mode.ends_with("error"));
            assert!(state.accept(&store, &request, Ok(result), now));
            assert_eq!(
                state.layer(document).map(|layer| layer.tokens().len()),
                mode.ends_with("null").then_some(0)
            );
            state.refresh(
                &project,
                *ready(&mut bridge, &signal, &project, &snapshot)
                    .await
                    .iter()
                    .next()
                    .unwrap(),
                now,
            );
            let [pending] = requested(&mut state, &store, &bridge, &project, document, now)
                .try_into()
                .unwrap_or_else(|_| panic!("{mode}: refresh requests at once"));
            assert!(state.is_requesting(document));
            state.tick(
                &store,
                false,
                styles(),
                |_, _| Providers {
                    all: HashSet::new(),
                    ready: HashSet::new(),
                },
                now,
            );
            assert!(pending.is_cancelled());
            assert!(state.layer(document).is_none());
            bridge.disconnect().await.unwrap();
            fixture.services.tasks.shutdown().await;
            assert_eq!(fixture.services.tasks.tracked_count(), 0);
        })
        .await
        .unwrap_or_else(|_| panic!("{mode}: deadline"));
    }
}

#[tokio::test]
async fn 실제_child의_refresh_요청은_승인되고_그_공급자의_문서를_즉시_다시_요청한다() {
    tokio::time::timeout(DEADLINE, async {
        let Opened {
            fixture,
            project,
            store,
            document,
            mut bridge,
            signal,
        } = open("--native-semantic-tokens-refresh");
        let snapshot = store.documents().snapshot(document).unwrap();
        let providers = ready(&mut bridge, &signal, &project, &snapshot).await;
        let mut state = State::default();
        let now = Instant::now();
        let [request] = requested(&mut state, &store, &bridge, &project, document, now)
            .try_into()
            .unwrap_or_else(|_| panic!("one request"));
        bridge.semantic_tokens(request.clone()).unwrap();
        let (early, result) = response(&mut bridge, &signal, &request).await;
        assert!(state.accept(&store, &request, result, now));
        let (refreshed_project, provider) = match early {
            Some(refresh) => refresh,
            None => refreshed(&mut bridge, &signal).await,
        };
        assert_eq!(refreshed_project, project);
        assert!(providers.contains(&provider));
        state.refresh(&project, provider, now);
        let [again] = requested(&mut state, &store, &bridge, &project, document, now)
            .try_into()
            .unwrap_or_else(|_| panic!("refresh requests at once"));
        assert_eq!(
            again.previous.as_ref().map(|(_, id)| id.as_str()),
            Some("full-1")
        );
        bridge.semantic_tokens(again.clone()).unwrap();
        let (_, result) = response(&mut bridge, &signal, &again).await;
        let [(_, Ok(Some(payload)))] = result.as_ref().unwrap().results.as_slice() else {
            panic!("refreshed payload");
        };
        assert_eq!(payload.result_id.as_deref(), Some("delta-2"));
        assert!(state.accept(&store, &again, result, now));
        assert_eq!(
            targets(&state, document),
            [(3..7, Target::Function), (20..25, Target::Variable)]
        );
        bridge.disconnect().await.unwrap();
        fixture.services.tasks.shutdown().await;
        assert_eq!(fixture.services.tasks.tracked_count(), 0);
    })
    .await
    .unwrap_or_else(|_| panic!("deadline"));
}
