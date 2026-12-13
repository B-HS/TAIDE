use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use egui::accesskit::{Node, NodeId, Role, Toggled};
use egui::{Context, Event, Key, Modifiers, PointerButton, Pos2, RawInput, Rect, Ui, Vec2, pos2};
use serde_json::{Value, json};
use taide_model::error::{AppError, AppErrorKind};
use taide_model::file::{FsChange, FsChangeKind};
use taide_model::ids::{PaneId, ProjectId, ShellSlotId, TabId};
use taide_model::layout::{
    DropEdge, LAYOUT_SCHEMA_VERSION, OpenTabInSplitRequest, PaneNode, ProjectLayout, Tab, TabKind,
    TabPathChange,
};
use taide_model::locale::ResolvedLocale;
use taide_model::project::{
    ProjectDisplay, ProjectRef, SessionShellState, ShellSlotTree, WindowChrome,
};
use taide_model::search::{
    ReplaceSkipReason, ReplaceSkippedFile, SearchFileMatches, SearchLineMatch, SearchQuery,
    SearchReplaceResult,
};
use taide_model::settings::{Settings, SettingsPatch};
use taide_model::theme::{ResolvedTheme, ThemeType};
use taide_model::tree::{TreeEntryKind, TreeRow, TreeRowPage};
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::view::ViewKey;
use taide_native_ui::commands::ShellIntent;
use taide_native_ui::delete_dialog::Request as DeleteRequest;
use taide_native_ui::explorer::{
    ClipboardEntry, ClipboardMode, CreateRequest, PasteRequest, RenameRequest,
};
use taide_native_ui::presentation;
use taide_native_ui::search_panel::Panel;
use taide_native_ui::search_stream::{Session, Streams};
use taide_native_ui::shell::{ExplorerMount, NativeShell, WindowScope};
use taide_native_ui::snapshot::ShellSnapshot;
use taide_native_ui::surfaces::explorer_search::ExplorerSearchSurfaces;
use taide_native_ui::symbol_sidebar::View;
use taide_native_ui::theme_editor_tokens::COLORS;
use taide_native_ui::tooltips::Provider;
use taide_remote_web::channels::{ChannelId, ChannelSubscription, Channels};
use taide_remote_web::explorer_ui::{
    ExplorerUi, MountKey, Request, SearchReveal, reveal_search_match,
};
use taide_remote_web::remote_surfaces::{
    Rejected, RemoteActions, RemoteRequests, RemoteState, RemoteSurfaces, unsent,
};
use taide_remote_web::{Delivery, InvokeError, ResponsePayload};
use taide_remote_wire::REMOTE_CHANNEL_PREFIX;
use taide_remote_wire::client::Client;
use taide_remote_wire::protocol::{channel_end_frame, channel_json_frame, response_frame};

const PROJECT: &str = "prj-synthetic";
const SLOT: &str = "slot-synthetic";
const PANE: &str = "pane-synthetic";
const TAB: &str = "tab-synthetic";
const ROOT: &str = "/synthetic";
const SOURCE_DIR: &str = "/synthetic/src";
const MAIN_FILE: &str = "/synthetic/src/main.rs";
const README_FILE: &str = "/synthetic/README.md";
const LICENSE_FILE: &str = "/synthetic/LICENSE";
const OPEN_TAB_FILE: &str = "/synthetic/notes.txt";
const SCREEN_WIDTH: f32 = 1280.0;
const SCREEN_HEIGHT: f32 = 720.0;
const FRAME_SECONDS: f64 = 1.0;
const CLICK_SECONDS: f64 = 0.05;
const THEME_COLOR: &str = "#123456";
const DESTINATION_EXISTS_KEY: &str = "error.file.destinationExists";
const PASTE_ATTEMPT_LIMIT: usize = 8;

struct Recorder {
    calls: Vec<(String, Value)>,
    explorer: ExplorerUi,
    channels: Channels,
    client: Client,
    requests: RemoteRequests,
    reported: Vec<Rejected>,
    notified: Vec<AppError>,
    theme: ResolvedTheme,
    tooltips: Provider,
    copied: Vec<String>,
    opened: Vec<(ProjectId, String, String, bool)>,
    reopened_with: Vec<(String, bool)>,
    successes: Vec<String>,
    warnings: Vec<(String, String)>,
    settings_failures: Vec<AppError>,
    settings: Option<Settings>,
}

impl Default for Recorder {
    fn default() -> Self {
        let mut client = Client::new();
        let connection = client.connection();
        client.opened(connection).unwrap();
        Self {
            calls: Vec::new(),
            explorer: ExplorerUi::default(),
            channels: Channels::new(),
            client,
            requests: RemoteRequests::default(),
            reported: Vec::new(),
            notified: Vec::new(),
            theme: theme(),
            tooltips: Provider::default(),
            copied: Vec::new(),
            opened: Vec::new(),
            reopened_with: Vec::new(),
            successes: Vec::new(),
            warnings: Vec::new(),
            settings_failures: Vec::new(),
            settings: None,
        }
    }
}

impl Recorder {
    fn server_text(&mut self, frame: &str) -> Delivery {
        let connection = self.client.connection();
        self.client.text(connection, frame).unwrap()
    }

    fn server_search_batch(&mut self, channel: u32, index: u32, batch: &SearchFileMatches) {
        let text = serde_json::to_string(batch).unwrap();
        let message = serde_json::from_str(&text).unwrap_or(Value::Null);
        let delivery = self.server_text(&channel_json_frame(channel, index, message));
        assert!(self.channels.dispatch(delivery));
    }

    fn server_channel_end(&mut self, channel: u32, index: u32) -> bool {
        let delivery = self.server_text(&channel_end_frame(channel, index));
        self.channels.dispatch(delivery)
    }

    fn server_response(&mut self, seq: u32, ok: bool, payload: Value) -> bool {
        let Delivery::Response { seq, result } =
            self.server_text(&response_frame(seq, ok, payload))
        else {
            panic!("response frame");
        };
        if let Some(rejected) = self.requests.response(seq, &result)
            && !self.explorer.retries(seq, &result)
        {
            self.report_rejection(rejected);
        }
        let handled = self.explorer.response(seq, &result);
        if handled {
            for request in self.explorer.take_follow_ups() {
                self.send_explorer_request(request);
            }
        }
        handled
    }

    fn send_explorer_request(&mut self, request: Request) {
        match request {
            Request::Delete { request, .. } => self.explorer.request_delete(request),
            Request::Open {
                project,
                path,
                title,
                preview,
            } => self.opened.push((project, path, title, preview)),
            request => {
                let call = request.call();
                match self.invoke(call.command, call.args) {
                    Ok(seq) => self.explorer.sent(seq, request),
                    Err(error) => {
                        if let Some(rejected) = unsent(call.command, &error) {
                            self.report_rejection(rejected);
                        }
                        self.explorer.failed(&request);
                    }
                }
            }
        }
    }

    fn respond_page(&mut self, command: &str, page: &TreeRowPage) {
        let (seq, _) = self.sent(command).pop().expect(command);
        assert!(self.server_response(seq, true, serde_json::to_value(page).unwrap()));
    }

    fn sent(&self, command: &str) -> Vec<(u32, Value)> {
        self.calls
            .iter()
            .enumerate()
            .filter(|(_, (name, _))| name == command)
            .map(|(index, (_, args))| (u32::try_from(index + 1).unwrap(), args.clone()))
            .collect()
    }
}

impl RemoteActions for Recorder {
    fn invoke(&mut self, command: &str, args: Value) -> Result<u32, InvokeError> {
        let invocation = self.client.invoke(command, args.clone())?;
        self.calls.push((command.into(), args));
        assert_eq!(usize::try_from(invocation.seq).unwrap(), self.calls.len());
        self.requests.sent(invocation.seq, command);
        Ok(invocation.seq)
    }

    fn notify_error(&mut self, error: AppError) {
        self.notified.push(error);
    }

    fn report_rejection(&mut self, rejected: Rejected) {
        self.reported.push(rejected);
    }

    fn toast_info(&mut self, _: String) {}

    fn toast_success(&mut self, message: String) {
        self.successes.push(message);
    }

    fn toast_warning(&mut self, title: String, description: String) {
        self.warnings.push((title, description));
    }

    fn settings_failed(&mut self, error: AppError) {
        self.settings_failures.push(error);
    }

    fn settings(&self) -> Option<&Settings> {
        self.settings.as_ref()
    }

    fn open_keybindings(&mut self, _: &Context) -> bool {
        true
    }

    fn show_tab(&mut self, _: &mut Ui, _: &ProjectId, _: &PaneId, _: &Tab) -> bool {
        true
    }

    fn explorer_ui(&mut self) -> Option<&mut ExplorerUi> {
        Some(&mut self.explorer)
    }

    fn open_channel(&mut self) -> Option<ChannelSubscription> {
        self.channels.open()
    }

    fn close_channel(&mut self, id: ChannelId) {
        let _ = self.channels.close(id);
    }

    fn copy_text(&mut self, text: &str) -> Result<(), ()> {
        self.copied.push(text.into());
        Ok(())
    }

    fn explorer_appearance(&mut self) -> Option<taide_native_ui::explorer::Appearance> {
        taide_native_ui::explorer::Appearance::new(&self.theme).ok()
    }

    fn symbol_appearance(&mut self) -> Option<taide_native_ui::symbol_outline::Appearance> {
        taide_native_ui::symbol_outline::Appearance::new(&self.theme).ok()
    }

    fn open_explorer_file(
        &mut self,
        project: ProjectId,
        path: String,
        title: String,
        preview: bool,
    ) {
        self.opened.push((project, path, title, preview));
    }

    fn preview_reopen_with(&mut self, path: &str, preview: bool) {
        self.reopened_with.push((path.into(), preview));
    }

    fn explorer_tooltips(&self) -> Option<Provider> {
        Some(self.tooltips.clone())
    }
}

fn theme() -> ResolvedTheme {
    ResolvedTheme {
        id: "taide-dark".into(),
        name: "Synthetic theme".into(),
        theme_type: ThemeType::Dark,
        colors: COLORS
            .iter()
            .flat_map(|(namespace, keys)| {
                keys.iter()
                    .map(move |key| (format!("{namespace}.{key}"), THEME_COLOR.into()))
            })
            .collect(),
        syntax: BTreeMap::new(),
        terminal: BTreeMap::new(),
        token_colors: None,
        syntax_overrides: Vec::new(),
        warnings: Vec::new(),
        author: None,
        license: None,
        source: None,
    }
}

fn locale() -> ResolvedLocale {
    ResolvedLocale {
        id: "en".into(),
        name: "English".into(),
        warnings: Vec::new(),
        messages: serde_json::from_str(include_str!(
            "../../../crates/taide-locale/resources/locales/en.json"
        ))
        .unwrap(),
    }
}

fn text(key: &str) -> String {
    presentation::message(&locale(), key, &[])
}

fn row(path: &str, kind: TreeEntryKind, depth: u32, expanded: bool) -> TreeRow {
    TreeRow {
        path: path.into(),
        name: path.rsplit('/').next().unwrap().into(),
        kind,
        depth,
        expanded,
        has_children: kind == TreeEntryKind::Directory,
    }
}

fn tree(rows: Vec<TreeRow>) -> TreeRowPage {
    TreeRowPage {
        total: u32::try_from(rows.len()).unwrap(),
        rows,
    }
}

fn collapsed_tree() -> TreeRowPage {
    tree(vec![
        row(SOURCE_DIR, TreeEntryKind::Directory, 0, false),
        row(README_FILE, TreeEntryKind::File, 0, false),
    ])
}

fn expanded_tree() -> TreeRowPage {
    tree(vec![
        row(SOURCE_DIR, TreeEntryKind::Directory, 0, true),
        row(MAIN_FILE, TreeEntryKind::File, 1, false),
        row(README_FILE, TreeEntryKind::File, 0, false),
    ])
}

fn server_error(error: &AppError) -> Value {
    serde_json::to_value(error).unwrap()
}

fn destination_exists(path: &str) -> AppError {
    AppError::localized(
        AppErrorKind::InvalidArgument,
        DESTINATION_EXISTS_KEY,
        &format!("destination already exists: {path}"),
    )
}

fn main_key() -> MountKey {
    MountKey::new(&project(), ExplorerMount::Slot(&slot()))
}

struct Harness {
    context: Context,
    snapshot: ShellSnapshot,
    recorder: Recorder,
    state: RemoteState,
    locale: ResolvedLocale,
    time: f64,
    nodes: Vec<(NodeId, Node)>,
}

impl Harness {
    fn new(snapshot: ShellSnapshot) -> Self {
        let context = Context::default();
        context.enable_accesskit();
        Self {
            context,
            snapshot,
            recorder: Recorder::default(),
            state: RemoteState::default(),
            locale: locale(),
            time: 0.0,
            nodes: Vec::new(),
        }
    }

    fn loaded(page: &TreeRowPage) -> Self {
        let mut harness = Self::new(snapshot());
        harness.frame(Vec::new());
        harness.recorder.respond_page("tree_rows", page);
        harness.frame(Vec::new());
        harness
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.frame_after(FRAME_SECONDS, events);
    }

    fn frame_after(&mut self, seconds: f64, events: Vec<Event>) {
        self.time += seconds;
        let theme = self.recorder.theme.clone();
        let shell = NativeShell {
            scope: WindowScope::Main,
            colors: presentation::shell_colors(&theme).unwrap(),
            has_title_bar: false,
        };
        let tooltips = self.recorder.tooltips.clone();
        let snapshot = &self.snapshot;
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(
                pos2(0.0, 0.0),
                Vec2::new(SCREEN_WIDTH, SCREEN_HEIGHT),
            )),
            time: Some(self.time),
            events,
            ..Default::default()
        };
        let mut surfaces = RemoteSurfaces::new(
            &mut self.recorder,
            snapshot,
            Some(self.locale.clone()),
            &mut self.state,
        );
        let mut output = self.context.run_ui(input, |ui| {
            tooltips.begin_frame(ui.ctx());
            surfaces.prepare(ui.ctx(), Some(&theme));
            let intents = shell.show(ui, snapshot, &mut surfaces);
            surfaces.dispatch(ui.ctx(), intents);
            tooltips.finish_frame(ui.ctx());
        });
        output.textures_delta.clear();
        self.nodes = output
            .platform_output
            .accesskit_update
            .map(|update| update.nodes)
            .unwrap_or_default();
    }

    fn find(&self, role: Role, label: &str) -> Option<&Node> {
        self.nodes
            .iter()
            .map(|(_, node)| node)
            .find(|node| node.role() == role && node.label() == Some(label))
    }

    fn center(&self, role: Role, label: &str) -> Pos2 {
        let bounds = self
            .find(role, label)
            .and_then(Node::bounds)
            .unwrap_or_else(|| {
                let labels: Vec<_> = self
                    .nodes
                    .iter()
                    .filter(|(_, node)| node.role() == role)
                    .map(|(_, node)| node.label())
                    .collect();
                panic!("{role:?} {label} not in {labels:?}")
            });
        pos2(
            ((bounds.x0 + bounds.x1) / 2.0) as f32,
            ((bounds.y0 + bounds.y1) / 2.0) as f32,
        )
    }

    fn click(&mut self, role: Role, label: &str, button: PointerButton) {
        let position = self.center(role, label);
        for (seconds, pressed) in [(FRAME_SECONDS, true), (CLICK_SECONDS, false)] {
            self.frame_after(
                seconds,
                vec![
                    Event::PointerMoved(position),
                    Event::PointerButton {
                        pos: position,
                        button,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
        self.frame(Vec::new());
    }

    fn menu(&mut self, row: &str, item: &str) {
        self.click(Role::Button, row, PointerButton::Secondary);
        self.click(Role::MenuItem, &text(item), PointerButton::Primary);
    }

    fn key(&mut self, key: Key) {
        self.frame(vec![Event::Key {
            key,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::NONE,
        }]);
        self.frame(Vec::new());
    }

    fn type_name(&mut self, name: &str) {
        self.frame(vec![Event::Text(name.into())]);
        self.key(Key::Enter);
    }

    fn new_file(&mut self, name: &str) {
        self.click(
            Role::Button,
            &text("explorer.newFile"),
            PointerButton::Primary,
        );
        self.type_name(name);
    }

    fn explorer(&self) -> &taide_native_ui::explorer::Explorer {
        &self
            .recorder
            .explorer
            .slot(&main_key())
            .expect("slot")
            .explorer
    }

    fn tooltip(&self) -> Option<String> {
        self.nodes
            .iter()
            .find(|(_, node)| node.role() == Role::Tooltip)
            .and_then(|(_, node)| node.label().map(str::to_owned))
    }

    fn manual_search(recent: &[&str]) -> Self {
        let mut harness = Self::loaded(&collapsed_tree());
        harness.recorder.settings = Some(Settings {
            search_on_type: false,
            recent_searches: recent.iter().map(|term| (*term).to_owned()).collect(),
            ..Settings::default()
        });
        harness
    }

    fn open_search(&mut self, replace: bool) {
        dispatch_intent(self, search_intent(replace));
        self.frame(Vec::new());
        self.frame(Vec::new());
    }

    fn type_text(&mut self, text: &str) {
        self.frame(vec![Event::Text(text.into())]);
    }

    fn search_for(&mut self, term: &str) -> SearchQuery {
        self.type_text(term);
        self.key(Key::Enter);
        let (_, args) = self.recorder.sent("search_run").pop().expect("search_run");
        serde_json::from_value(args["query"].clone()).unwrap()
    }

    fn answer_search(&mut self, batch: &SearchFileMatches) {
        let (seq, args) = self.recorder.sent("search_run").pop().expect("search_run");
        let channel = server_channel_id(&args["onMatch"]);
        self.recorder.server_search_batch(channel, 0, batch);
        self.recorder
            .explorer
            .flush_search_channels(&mut self.recorder.channels);
        let total = u32::try_from(batch.matches.len()).unwrap();
        assert!(self.recorder.server_response(seq, true, json!(total)));
        self.frame(Vec::new());
    }

    fn search_panel(&self) -> &Panel {
        self.recorder
            .explorer
            .slot(&main_key())
            .and_then(|slot| slot.search.as_ref())
            .expect("search panel")
    }

    fn is_enabled(&self, role: Role, label: &str) -> bool {
        self.find(role, label)
            .is_some_and(|node| !node.is_disabled())
    }
}

fn project() -> ProjectId {
    ProjectId(PROJECT.into())
}

fn slot() -> ShellSlotId {
    ShellSlotId(SLOT.into())
}

fn page() -> taide_model::tree::TreeRowPage {
    serde_json::from_value(json!({
        "total": 1,
        "rows": [{
            "path": "/synthetic/src/main.rs",
            "name": "main.rs",
            "kind": "file",
            "depth": 0,
            "expanded": false,
            "hasChildren": false,
        }],
    }))
    .unwrap()
}

fn snapshot() -> ShellSnapshot {
    let project = project();
    let pane = PaneId(PANE.into());
    let slot = slot();
    ShellSnapshot {
        projects: vec![ProjectRef {
            id: project.clone(),
            root: ROOT.into(),
            name: "Synthetic".into(),
            display: ProjectDisplay::default(),
            root_missing: false,
        }],
        groups: Vec::new(),
        shell: SessionShellState {
            tree: Some(ShellSlotTree::Leaf {
                slot_id: slot.clone(),
                project_id: project.clone(),
            }),
            focused: Some(slot),
            window_chrome: WindowChrome::default(),
        },
        layouts: HashMap::from([(
            project,
            ProjectLayout {
                version: LAYOUT_SCHEMA_VERSION,
                root: PaneNode::Leaf {
                    id: pane.clone(),
                    tabs: vec![Tab {
                        id: TabId(TAB.into()),
                        kind: TabKind::File {
                            path: OPEN_TAB_FILE.into(),
                        },
                        title: "notes.txt".into(),
                        pinned: false,
                        preview: false,
                        dirty: false,
                        view_state: None,
                    }],
                    active: Some(TabId(TAB.into())),
                },
                focused_pane: pane,
                revision: 1,
                closed_tabs: Vec::new(),
                auxiliary_windows: Vec::new(),
                shell_view: Default::default(),
            },
        )]),
        hide_status_in_zen: false,
        resizer_thickness: 4.0,
        welcome_on_empty_editor: false,
    }
}

#[test]
fn tree_rows_응답은_프로젝트_slot_페이지로_반영된다() {
    let snapshot = snapshot();
    let project = project();
    let slot = slot();
    let mount = ExplorerMount::Slot(&slot);
    let key = MountKey::new(&project, mount);
    let mut recorder = Recorder::default();
    let context = Context::default();
    let mut state = RemoteState::default();
    {
        let mut surfaces = RemoteSurfaces::new(&mut recorder, &snapshot, None, &mut state);
        let frame = surfaces.begin_explorer(&project, mount);
        surfaces.finish_explorer(&context, &project, mount, frame);
    }
    assert_eq!(recorder.calls.len(), 1);
    assert_eq!(recorder.calls[0].0, "tree_rows");
    assert_eq!(
        recorder.calls[0].1,
        json!({"projectId": PROJECT, "offset": 0, "limit": null})
    );
    let result = Ok(ResponsePayload::Json(json!({
        "total": 1,
        "rows": [{
            "path": "/synthetic/src/main.rs",
            "name": "main.rs",
            "kind": "file",
            "depth": 0,
            "expanded": false,
            "hasChildren": false,
        }],
    })));
    assert!(recorder.explorer.response(1, &result));
    let page = recorder.explorer.page(&key).expect("page cached");
    assert_eq!(page.total, 1);
    assert_eq!(page.rows[0].path, "/synthetic/src/main.rs");
}

#[test]
fn 폴더_행을_두_번_누르면_tree_toggle_서버_인자로_펼치고_접은_응답_page를_반영한다() {
    let mut harness = Harness::loaded(&collapsed_tree());
    harness.click(Role::Button, "src", PointerButton::Primary);
    let (seq, args) = harness.recorder.sent("tree_toggle")[0].clone();
    assert_eq!(
        serde_json::from_value::<ProjectId>(args["projectId"].clone()).unwrap(),
        project()
    );
    assert_eq!(server_string(&args, "path"), SOURCE_DIR);
    let expanded = serde_json::to_value(expanded_tree()).unwrap();
    assert!(harness.recorder.server_response(seq, true, expanded));
    harness.frame(Vec::new());
    assert!(harness.find(Role::Button, "main.rs").is_some());
    harness.click(Role::Button, "src", PointerButton::Primary);
    let toggles = harness.recorder.sent("tree_toggle");
    assert_eq!(toggles.len(), 2);
    assert_eq!(server_string(&toggles[1].1, "path"), SOURCE_DIR);
    harness
        .recorder
        .respond_page("tree_toggle", &collapsed_tree());
    harness.frame(Vec::new());
    assert!(harness.find(Role::Button, "main.rs").is_none());
}

fn fs_changed(kind: FsChangeKind, paths: &[&str], from_app: bool) -> String {
    let change = FsChange {
        kind,
        paths: paths.iter().map(|path| (*path).into()).collect(),
        from_app,
    };
    json!({"projectId": project(), "change": change}).to_string()
}

fn deliver_event(recorder: &mut Recorder, name: &str, payload: &str) {
    for request in recorder.explorer.event(name, payload) {
        recorder.send_explorer_request(request);
    }
}

fn answer_refreshes_in_turn(recorder: &mut Recorder, page: &TreeRowPage) -> Vec<String> {
    let mut dirs = Vec::new();
    while let Some((seq, args)) = recorder.sent("tree_refresh").get(dirs.len()).cloned() {
        dirs.push(server_string(&args, "dir"));
        assert_eq!(recorder.sent("tree_refresh").len(), dirs.len());
        assert!(recorder.server_response(seq, true, serde_json::to_value(page).unwrap()));
    }
    dirs
}

fn latest_tree() -> TreeRowPage {
    tree(vec![
        row(SOURCE_DIR, TreeEntryKind::Directory, 0, true),
        row(MAIN_FILE, TreeEntryKind::File, 1, false),
        row(LICENSE_FILE, TreeEntryKind::File, 0, false),
        row(README_FILE, TreeEntryKind::File, 0, false),
    ])
}

#[test]
fn fs_changed는_이전_페이지를_유지한_채_바뀐_폴더를_tree_refresh로_다시_읽어_교체한다() {
    let mut harness = Harness::loaded(&collapsed_tree());
    let payload = fs_changed(FsChangeKind::Created, &[MAIN_FILE], false);
    deliver_event(&mut harness.recorder, "fs:changed", &payload);
    assert_eq!(
        harness.recorder.explorer.page(&main_key()),
        Some(&collapsed_tree())
    );
    harness.frame(Vec::new());
    assert!(harness.find(Role::Button, "README.md").is_some());
    let refreshes = harness.recorder.sent("tree_refresh");
    assert_eq!(refreshes.len(), 1);
    assert_eq!(
        serde_json::from_value::<ProjectId>(refreshes[0].1["projectId"].clone()).unwrap(),
        project()
    );
    assert_eq!(
        serde_json::from_value::<String>(refreshes[0].1["dir"].clone()).unwrap(),
        SOURCE_DIR
    );
    harness
        .recorder
        .respond_page("tree_refresh", &expanded_tree());
    harness.frame(Vec::new());
    assert!(harness.find(Role::Button, "main.rs").is_some());
}

#[test]
fn 앱_자신의_내용_저장_fs_changed는_트리를_다시_읽지_않는다() {
    let mut harness = Harness::loaded(&collapsed_tree());
    let calls = harness.recorder.calls.len();
    let payload = fs_changed(FsChangeKind::Modified, &[README_FILE], true);
    deliver_event(&mut harness.recorder, "fs:changed", &payload);
    assert_eq!(harness.recorder.calls.len(), calls);
    let payload = fs_changed(FsChangeKind::Removed, &[README_FILE], true);
    deliver_event(&mut harness.recorder, "fs:changed", &payload);
    assert_eq!(harness.recorder.sent("tree_refresh").len(), 1);
}

#[test]
fn 감시_새로고침이_실패하면_tree_rows로_다시_읽는다() {
    let mut harness = Harness::loaded(&collapsed_tree());
    let payload = fs_changed(FsChangeKind::Created, &[MAIN_FILE], false);
    deliver_event(&mut harness.recorder, "fs:changed", &payload);
    let (seq, _) = harness.recorder.sent("tree_refresh")[0].clone();
    let error = AppError::NotFound(SOURCE_DIR.into());
    assert!(
        harness
            .recorder
            .server_response(seq, false, server_error(&error))
    );
    assert_eq!(harness.recorder.sent("tree_rows").len(), 2);
    assert!(harness.recorder.reported.is_empty());
}

#[test]
fn rescan_required는_루트와_펼친_폴더를_다시_읽는다() {
    let mut harness = Harness::loaded(&expanded_tree());
    deliver_event(
        &mut harness.recorder,
        "fs:rescan-required",
        &json!({"projectId": project()}).to_string(),
    );
    assert_eq!(
        harness.recorder.explorer.page(&main_key()),
        Some(&expanded_tree())
    );
    let dirs = answer_refreshes_in_turn(&mut harness.recorder, &expanded_tree());
    assert_eq!(dirs, vec![ROOT.to_owned(), SOURCE_DIR.to_owned()]);
    assert_eq!(harness.recorder.sent("tree_rows").len(), 2);
}

#[test]
fn 여러_폴더_fs_changed는_한_폴더씩_차례로_읽고_끝에_tree_rows를_읽는다() {
    let mut harness = Harness::loaded(&expanded_tree());
    let payload = fs_changed(FsChangeKind::Created, &[MAIN_FILE, LICENSE_FILE], false);
    deliver_event(&mut harness.recorder, "fs:changed", &payload);
    let first = harness.recorder.sent("tree_refresh");
    assert_eq!(first.len(), 1);
    assert_eq!(server_string(&first[0].1, "dir"), SOURCE_DIR);
    let error = AppError::NotFound(SOURCE_DIR.into());
    assert!(
        harness
            .recorder
            .server_response(first[0].0, false, server_error(&error))
    );
    let refreshes = harness.recorder.sent("tree_refresh");
    assert_eq!(refreshes.len(), 2);
    assert_eq!(server_string(&refreshes[1].1, "dir"), ROOT);
    assert_eq!(harness.recorder.sent("tree_rows").len(), 1);
    let payload = serde_json::to_value(expanded_tree()).unwrap();
    assert!(
        harness
            .recorder
            .server_response(refreshes[1].0, true, payload)
    );
    assert_eq!(harness.recorder.sent("tree_rows").len(), 2);
    harness.recorder.respond_page("tree_rows", &latest_tree());
    assert_eq!(
        harness.recorder.explorer.page(&main_key()),
        Some(&latest_tree())
    );
    harness.frame(Vec::new());
    assert!(harness.find(Role::Button, "LICENSE").is_some());
    assert!(harness.recorder.reported.is_empty());
}

#[test]
fn delete_확정은_file_delete와_deleted_path_change를_보낸다() {
    let project = project();
    let key = MountKey::new(&project, ExplorerMount::Slot(&slot()));
    let request = DeleteRequest {
        project: project.clone(),
        path: "/synthetic/a.rs".into(),
        name: "a.rs".into(),
    };
    let call = Request::Delete {
        key: key.clone(),
        request: request.clone(),
    }
    .call();
    assert_eq!(call.command, "file_delete");
    assert_eq!(call.args, json!({"path": "/synthetic/a.rs"}));

    let mut ui = ExplorerUi::default();
    ui.sent_delete(1, request);
    assert!(ui.response(1, &Ok(ResponsePayload::Json(json!({})))));
    let follow = ui.take_follow_ups();
    assert_eq!(follow.len(), 1);
    let change = follow[0].call();
    assert_eq!(change.command, "layout_apply_path_change");
    assert_eq!(
        change.args,
        json!({
            "projectId": PROJECT,
            "change": {"kind": "deleted", "path": "/synthetic/a.rs"},
        })
    );
}

#[test]
fn 툴바_새_폴더는_실제_입력에서_is_dir_true인_file_create를_보내고_성공_뒤_draft를_닫는다() {
    let mut harness = Harness::loaded(&collapsed_tree());
    harness.click(Role::Button, "README.md", PointerButton::Primary);
    harness.click(
        Role::Button,
        &text("explorer.newFolder"),
        PointerButton::Primary,
    );
    harness.type_name("assets");
    let (seq, args) = harness.recorder.sent("file_create")[0].clone();
    assert_eq!(server_string(&args, "path"), "/synthetic/assets");
    assert!(serde_json::from_value::<bool>(args["isDir"].clone()).unwrap());
    assert!(harness.recorder.server_response(seq, true, Value::Null));
    let refreshes = harness.recorder.sent("tree_refresh");
    assert_eq!(server_string(&refreshes[0].1, "dir"), ROOT);
    let created = tree(vec![
        row("/synthetic/assets", TreeEntryKind::Directory, 0, false),
        row(SOURCE_DIR, TreeEntryKind::Directory, 0, false),
        row(README_FILE, TreeEntryKind::File, 0, false),
    ]);
    harness.recorder.respond_page("tree_refresh", &created);
    harness.frame(Vec::new());
    assert!(harness.explorer().create.is_none());
    assert!(harness.find(Role::Button, "assets").is_some());
    assert!(
        harness
            .recorder
            .opened
            .iter()
            .all(|(_, path, _, _)| path != "/synthetic/assets")
    );
}

#[test]
fn 행_메뉴_이름_변경은_실제_입력에서_file_rename과_renamed_경로_변경을_서버_형태로_보낸다() {
    let mut harness = Harness::loaded(&expanded_tree());
    harness.menu("main.rs", "explorer.rename");
    harness.frame(vec![Event::Key {
        key: Key::A,
        physical_key: None,
        pressed: true,
        repeat: false,
        modifiers: Modifiers::COMMAND,
    }]);
    harness.type_name("lib.rs");
    let (seq, args) = harness.recorder.sent("file_rename")[0].clone();
    assert_eq!(server_string(&args, "from"), MAIN_FILE);
    assert_eq!(server_string(&args, "to"), "/synthetic/src/lib.rs");
    assert!(harness.recorder.server_response(seq, true, Value::Null));
    let (_, change) = harness.recorder.sent("layout_apply_path_change")[0].clone();
    assert_eq!(
        serde_json::from_value::<ProjectId>(change["projectId"].clone()).unwrap(),
        project()
    );
    assert_eq!(
        serde_json::from_value::<TabPathChange>(change["change"].clone()).unwrap(),
        TabPathChange::Renamed {
            from: MAIN_FILE.into(),
            to: "/synthetic/src/lib.rs".into(),
        }
    );
    let refreshes = harness.recorder.sent("tree_refresh");
    assert_eq!(server_string(&refreshes[0].1, "dir"), SOURCE_DIR);
}

#[test]
fn 행_메뉴_복사_붙여넣기는_실제_메뉴에서_충돌_이름을_붙인_file_copy를_서버_형태로_보낸다() {
    let mut harness = Harness::loaded(&expanded_tree());
    harness.menu("main.rs", "explorer.copy");
    harness.menu("src", "explorer.paste");
    let copies = harness.recorder.sent("file_copy");
    assert_eq!(copies.len(), 1);
    assert_eq!(server_string(&copies[0].1, "from"), MAIN_FILE);
    assert_eq!(
        server_string(&copies[0].1, "to"),
        "/synthetic/src/main copy.rs"
    );
}

#[test]
fn 행_메뉴_잘라내기_붙여넣기는_file_rename_뒤_두_폴더를_차례로_읽는다() {
    let mut harness = Harness::loaded(&expanded_tree());
    harness.menu("main.rs", "explorer.cut");
    harness.menu("README.md", "explorer.paste");
    assert!(harness.recorder.sent("file_copy").is_empty());
    let (seq, args) = harness.recorder.sent("file_rename")[0].clone();
    assert_eq!(server_string(&args, "from"), MAIN_FILE);
    assert_eq!(server_string(&args, "to"), "/synthetic/main.rs");
    assert!(harness.recorder.server_response(seq, true, Value::Null));
    let (_, change) = harness.recorder.sent("layout_apply_path_change")[0].clone();
    assert_eq!(
        serde_json::from_value::<TabPathChange>(change["change"].clone()).unwrap(),
        TabPathChange::Renamed {
            from: MAIN_FILE.into(),
            to: "/synthetic/main.rs".into(),
        }
    );
    let moved = tree(vec![
        row(SOURCE_DIR, TreeEntryKind::Directory, 0, true),
        row("/synthetic/main.rs", TreeEntryKind::File, 0, false),
        row(README_FILE, TreeEntryKind::File, 0, false),
    ]);
    let dirs = answer_refreshes_in_turn(&mut harness.recorder, &moved);
    assert_eq!(dirs, vec![SOURCE_DIR.to_owned(), ROOT.to_owned()]);
    let (_, reveal) = harness.recorder.sent("tree_reveal")[0].clone();
    assert_eq!(server_string(&reveal, "path"), "/synthetic/main.rs");
    harness.recorder.respond_page("tree_reveal", &moved);
    harness.frame(Vec::new());
    assert!(harness.explorer().clipboard().is_none());
    assert_eq!(
        harness.explorer().selected.as_deref(),
        Some("/synthetic/main.rs")
    );
}

fn file_operations(key: &MountKey) -> Vec<Request> {
    vec![
        Request::Create {
            key: key.clone(),
            request: CreateRequest {
                token: 1,
                mount: None,
                path: "/synthetic/main.rs".into(),
                parent: "/synthetic".into(),
                kind: TreeEntryKind::File,
            },
        },
        Request::Rename {
            key: key.clone(),
            request: RenameRequest {
                token: 2,
                mount: None,
                from: "/synthetic/old.rs".into(),
                to: "/synthetic/main.rs".into(),
            },
        },
        Request::Paste {
            key: key.clone(),
            request: PasteRequest {
                token: 3,
                entry: ClipboardEntry {
                    mode: ClipboardMode::Copy,
                    path: "/synthetic/src".into(),
                    kind: TreeEntryKind::Directory,
                },
                target: "/synthetic/src/inner".into(),
                sibling_names: BTreeSet::new(),
                conflict_suffix: "copy".into(),
            },
            attempt: 0,
        },
    ]
}

fn finish_with(recorder: &mut Recorder, requests: Vec<Request>) {
    let snapshot = snapshot();
    let project = project();
    let slot = slot();
    let mount = ExplorerMount::Slot(&slot);
    let key = MountKey::new(&project, mount);
    recorder.explorer.set_page(key, page());
    let context = Context::default();
    let mut state = RemoteState::default();
    let mut surfaces = RemoteSurfaces::new(recorder, &snapshot, None, &mut state);
    let mut frame = surfaces.begin_explorer(&project, mount);
    for request in requests {
        frame.push(request);
    }
    surfaces.finish_explorer(&context, &project, mount, frame);
}

#[test]
fn 파일_만들기_이름_변경_붙여넣기_삭제의_서버_거부는_원본처럼_오류_toast로_올라온다() {
    let project = project();
    let key = MountKey::new(&project, ExplorerMount::Slot(&slot()));
    let mut recorder = Recorder::default();
    finish_with(&mut recorder, file_operations(&key));
    let request = DeleteRequest {
        project: project.clone(),
        path: "/synthetic/locked.rs".into(),
        name: "locked.rs".into(),
    };
    let call = Request::Delete {
        key: key.clone(),
        request: request.clone(),
    }
    .call();
    let delete = recorder.invoke(call.command, call.args).unwrap();
    recorder.explorer.sent_delete(delete, request);

    let exists = AppError::InvalidArgument("already exists: /synthetic/main.rs".into());
    let copy_into_self = AppError::localized(
        AppErrorKind::InvalidArgument,
        "error.file.copyIntoSelf",
        "cannot copy a folder into itself",
    );
    let trash = AppError::localized(
        AppErrorKind::Io,
        "error.file.trashFailed",
        "could not move to trash",
    );
    let failures = [
        ("file_create", exists.clone()),
        ("file_rename", exists.clone()),
        ("file_copy", copy_into_self.clone()),
        ("file_delete", trash.clone()),
    ];
    for (command, error) in &failures {
        let (seq, _) = recorder.sent(command)[0].clone();
        assert!(recorder.server_response(seq, false, serde_json::to_value(error).unwrap()));
    }
    assert!(recorder.explorer.take_follow_ups().is_empty());
    assert_eq!(
        format!("{:?}", recorder.reported),
        format!(
            "{:?}",
            vec![
                Rejected::Describe(exists.clone()),
                Rejected::Describe(exists),
                Rejected::Describe(copy_into_self),
                Rejected::Describe(trash),
            ]
        )
    );
}

#[test]
fn 보낼_수_없는_파일_조작은_오류로_알리고_트리_명령_실패는_알리지_않는다() {
    let project = project();
    let key = MountKey::new(&project, ExplorerMount::Slot(&slot()));
    let mut recorder = Recorder::default();
    recorder.client.dispose();
    let mut requests = file_operations(&key);
    requests.truncate(1);
    requests.push(Request::Toggle {
        key: key.clone(),
        path: "/synthetic/src".into(),
    });
    finish_with(&mut recorder, requests);
    assert!(recorder.calls.is_empty());
    assert_eq!(
        format!("{:?}", recorder.reported),
        format!(
            "{:?}",
            vec![Rejected::Describe(AppError::Internal(format!(
                "file_create: {:?}",
                InvokeError::Closed
            )))]
        )
    );
}

fn server_string(args: &Value, key: &str) -> String {
    serde_json::from_value(args[key].clone()).unwrap_or_else(|error| panic!("{key}: {error}"))
}

#[test]
fn 폴더_클릭의_tree_toggle_응답_page가_화면에_반영된다() {
    let mut harness = Harness::loaded(&collapsed_tree());
    assert!(harness.find(Role::Button, "main.rs").is_none());
    harness.click(Role::Button, "src", PointerButton::Primary);
    let toggles = harness.recorder.sent("tree_toggle");
    assert_eq!(toggles.len(), 1);
    assert_eq!(server_string(&toggles[0].1, "path"), SOURCE_DIR);
    harness
        .recorder
        .respond_page("tree_toggle", &expanded_tree());
    assert_eq!(
        harness.recorder.explorer.page(&main_key()),
        Some(&expanded_tree())
    );
    harness.frame(Vec::new());
    assert!(harness.find(Role::Button, "main.rs").is_some());
}

#[test]
fn 툴바_새로고침은_루트와_펼친_폴더를_읽고_모두_접기와_함께_응답_page를_반영한다() {
    let mut harness = Harness::loaded(&expanded_tree());
    harness.click(
        Role::Button,
        &text("explorer.refresh"),
        PointerButton::Primary,
    );
    let dirs = answer_refreshes_in_turn(&mut harness.recorder, &latest_tree());
    assert_eq!(dirs, vec![ROOT.to_owned(), SOURCE_DIR.to_owned()]);
    harness.frame(Vec::new());
    assert!(harness.find(Role::Button, "LICENSE").is_some());
    harness.click(
        Role::Button,
        &text("explorer.collapseAll"),
        PointerButton::Primary,
    );
    harness
        .recorder
        .respond_page("tree_collapse_all", &collapsed_tree());
    harness.frame(Vec::new());
    assert!(harness.find(Role::Button, "main.rs").is_none());
    assert_eq!(
        harness.recorder.explorer.page(&main_key()),
        Some(&collapsed_tree())
    );
}

#[test]
fn 툴바_새로고침은_앞_폴더_응답이_온_뒤에_다음_폴더를_읽어_마지막_응답_page를_남긴다() {
    let mut harness = Harness::loaded(&expanded_tree());
    harness.click(
        Role::Button,
        &text("explorer.refresh"),
        PointerButton::Primary,
    );
    let first = harness.recorder.sent("tree_refresh");
    assert_eq!(first.len(), 1);
    assert_eq!(server_string(&first[0].1, "dir"), ROOT);
    let payload = serde_json::to_value(expanded_tree()).unwrap();
    assert!(harness.recorder.server_response(first[0].0, true, payload));
    let refreshes = harness.recorder.sent("tree_refresh");
    assert_eq!(refreshes.len(), 2);
    assert_eq!(server_string(&refreshes[1].1, "dir"), SOURCE_DIR);
    let payload = serde_json::to_value(latest_tree()).unwrap();
    assert!(
        harness
            .recorder
            .server_response(refreshes[1].0, true, payload)
    );
    assert_eq!(
        harness.recorder.explorer.page(&main_key()),
        Some(&latest_tree())
    );
    assert_eq!(harness.recorder.sent("tree_refresh").len(), 2);
    assert_eq!(harness.recorder.sent("tree_rows").len(), 1);
}

#[test]
fn 선택이_없을_때_툴바_새_파일은_프로젝트_루트에_만들고_헤더는_프로젝트_이름이다() {
    let mut harness = Harness::loaded(&collapsed_tree());
    assert_eq!(harness.explorer().title.as_deref(), Some("Synthetic"));
    assert_eq!(harness.explorer().root.as_deref(), Some(ROOT));
    harness.new_file("root.rs");
    let creates = harness.recorder.sent("file_create");
    assert_eq!(creates.len(), 1);
    assert_eq!(server_string(&creates[0].1, "path"), "/synthetic/root.rs");
    assert!(!serde_json::from_value::<bool>(creates[0].1["isDir"].clone()).unwrap());
}

#[test]
fn 만들기_성공_뒤_draft가_닫히고_새_파일을_선택하며_다음_만들기가_열린다() {
    let mut harness = Harness::loaded(&expanded_tree());
    harness.click(Role::Button, "main.rs", PointerButton::Primary);
    harness.new_file("new.rs");
    let (seq, args) = harness.recorder.sent("file_create")[0].clone();
    assert_eq!(server_string(&args, "path"), "/synthetic/src/new.rs");
    assert!(harness.recorder.server_response(seq, true, Value::Null));
    let refreshes = harness.recorder.sent("tree_refresh");
    assert_eq!(refreshes.len(), 1);
    assert_eq!(server_string(&refreshes[0].1, "dir"), SOURCE_DIR);
    let created = tree(vec![
        row(SOURCE_DIR, TreeEntryKind::Directory, 0, true),
        row(MAIN_FILE, TreeEntryKind::File, 1, false),
        row("/synthetic/src/new.rs", TreeEntryKind::File, 1, false),
        row(README_FILE, TreeEntryKind::File, 0, false),
    ]);
    harness.recorder.respond_page("tree_refresh", &created);
    harness.frame(Vec::new());
    assert!(harness.explorer().create.is_none());
    assert_eq!(
        harness.explorer().selected.as_deref(),
        Some("/synthetic/src/new.rs")
    );
    assert!(harness.find(Role::Button, "new.rs").is_some());
    harness.new_file("second.rs");
    assert_eq!(harness.recorder.sent("file_create").len(), 2);
}

#[test]
fn 접힌_폴더의_새_파일은_toggle_응답_뒤_draft를_연다() {
    let mut harness = Harness::loaded(&collapsed_tree());
    harness.click(Role::Button, "README.md", PointerButton::Primary);
    harness.menu("src", "explorer.newFile");
    assert_eq!(harness.recorder.sent("tree_toggle").len(), 1);
    harness
        .recorder
        .respond_page("tree_toggle", &expanded_tree());
    harness.frame(Vec::new());
    let draft = harness.explorer().create.as_ref().expect("create draft");
    assert_eq!(draft.parent, SOURCE_DIR);
}

#[test]
fn 서버가_거부한_만들기는_draft_입력에_원본_오류_문구를_보이고_다시_보낼_수_있다() {
    let mut harness = Harness::loaded(&expanded_tree());
    harness.click(Role::Button, "main.rs", PointerButton::Primary);
    harness.new_file("taken.rs");
    let (seq, _) = harness.recorder.sent("file_create")[0].clone();
    let error = AppError::InvalidArgument("already exists: /synthetic/src/taken.rs".into());
    assert!(
        harness
            .recorder
            .server_response(seq, false, server_error(&error))
    );
    harness.frame(Vec::new());
    harness.frame(Vec::new());
    let message = taide_native_ui::toast::describe_error(&locale(), &error);
    let draft = harness.explorer().create.as_ref().expect("draft stays");
    assert_eq!(draft.input.error.as_deref(), Some(message.as_str()));
    assert_eq!(harness.tooltip().as_deref(), Some(message.as_str()));
    assert_eq!(
        format!("{:?}", harness.recorder.reported),
        format!("{:?}", vec![Rejected::Describe(error)])
    );
    harness.key(Key::Enter);
    assert_eq!(harness.recorder.sent("file_create").len(), 2);
}

#[test]
fn 이름_변경_성공과_실패는_rename_draft를_닫거나_오류를_남긴다() {
    let mut harness = Harness::loaded(&expanded_tree());
    let key = main_key();
    let rows = expanded_tree().rows;
    let request = {
        let mut frame =
            harness
                .recorder
                .explorer
                .begin(&project(), ExplorerMount::Slot(&slot()), None, None);
        let explorer = &mut frame.slot.as_mut().unwrap().explorer;
        explorer.start_rename(&rows[1]);
        explorer.rename.as_mut().unwrap().name = "lib.rs".into();
        let request = explorer.commit_rename(&rows, &locale()).unwrap();
        assert!(harness.recorder.explorer.finish(frame).is_empty());
        request
    };
    finish_with_key(
        &mut harness.recorder,
        &key,
        Request::Rename {
            key: key.clone(),
            request,
        },
    );
    let (seq, _) = harness.recorder.sent("file_rename")[0].clone();
    let error = AppError::InvalidArgument("already exists: /synthetic/src/lib.rs".into());
    assert!(
        harness
            .recorder
            .server_response(seq, false, server_error(&error))
    );
    harness.frame(Vec::new());
    let message = taide_native_ui::toast::describe_error(&locale(), &error);
    let draft = harness.explorer().rename.as_ref().expect("rename stays");
    assert_eq!(draft.error.as_deref(), Some(message.as_str()));
    harness.key(Key::Enter);
    let (seq, _) = harness.recorder.sent("file_rename")[1].clone();
    assert!(harness.recorder.server_response(seq, true, Value::Null));
    let renamed = tree(vec![
        row(SOURCE_DIR, TreeEntryKind::Directory, 0, true),
        row("/synthetic/src/lib.rs", TreeEntryKind::File, 1, false),
        row(README_FILE, TreeEntryKind::File, 0, false),
    ]);
    harness.recorder.respond_page("tree_refresh", &renamed);
    harness.frame(Vec::new());
    assert!(harness.explorer().rename.is_none());
    assert_eq!(
        harness.explorer().selected.as_deref(),
        Some("/synthetic/src/lib.rs")
    );
}

fn finish_with_key(recorder: &mut Recorder, key: &MountKey, request: Request) {
    let snapshot = snapshot();
    let project = key.project().clone();
    let slot = slot();
    let mount = ExplorerMount::Slot(&slot);
    let context = Context::default();
    let mut state = RemoteState::default();
    let mut surfaces = RemoteSurfaces::new(recorder, &snapshot, None, &mut state);
    let mut frame = surfaces.begin_explorer(&project, mount);
    frame.push(request);
    surfaces.finish_explorer(&context, &project, mount, frame);
}

#[test]
fn 사이드바를_그리기_전에_온_탐색기_보기와_검색_intent도_아이콘이_있는_slot을_만든다() {
    let mut harness = Harness::new(snapshot());
    {
        let mut surfaces = RemoteSurfaces::new(
            &mut harness.recorder,
            &harness.snapshot,
            Some(locale()),
            &mut harness.state,
        );
        surfaces.dispatch(
            &harness.context,
            vec![ShellIntent::ExplorerSearch(
                taide_native_ui::intents::explorer_search::Intent::ShowExplorer {
                    project: project(),
                    slot: slot(),
                },
            )],
        );
    }
    harness
        .recorder
        .respond_page("tree_rows", &collapsed_tree());
    harness.frame(Vec::new());
    assert!(
        harness
            .find(Role::Button, &text("explorer.newFile"))
            .is_some()
    );
    assert!(harness.find(Role::Button, "README.md").is_some());

    let mut ui = ExplorerUi::default();
    let auxiliary = MountKey::new(&project(), ExplorerMount::Auxiliary(1));
    ui.open_search(
        &project(),
        ExplorerMount::Auxiliary(1),
        taide_native_ui::search_panel::Request::default(),
    );
    let state = ui.slot(&auxiliary).expect("slot");
    assert!(state.icons.is_some() && state.nav_icons.is_some());
}

fn paste_request(mode: ClipboardMode, target: &str) -> PasteRequest {
    PasteRequest {
        token: 1,
        entry: ClipboardEntry {
            mode,
            path: MAIN_FILE.into(),
            kind: TreeEntryKind::File,
        },
        target: target.into(),
        sibling_names: BTreeSet::new(),
        conflict_suffix: text("explorer.pasteConflictSuffix"),
    }
}

#[test]
fn 붙여넣기_대상이_이미_있으면_오류_없이_다음_고유_이름으로_다시_보내고_붙인_항목을_선택한다() {
    let mut harness = Harness::loaded(&collapsed_tree());
    let key = main_key();
    finish_with_key(
        &mut harness.recorder,
        &key,
        Request::Paste {
            key: key.clone(),
            request: paste_request(ClipboardMode::Copy, SOURCE_DIR),
            attempt: 0,
        },
    );
    let (seq, args) = harness.recorder.sent("file_copy")[0].clone();
    assert_eq!(server_string(&args, "from"), MAIN_FILE);
    assert_eq!(server_string(&args, "to"), MAIN_FILE);
    let exists = destination_exists(MAIN_FILE);
    assert!(
        harness
            .recorder
            .server_response(seq, false, server_error(&exists))
    );
    assert!(harness.recorder.reported.is_empty());
    let copies = harness.recorder.sent("file_copy");
    assert_eq!(copies.len(), 2);
    assert_eq!(
        server_string(&copies[1].1, "to"),
        "/synthetic/src/main copy.rs"
    );
    assert!(
        harness
            .recorder
            .server_response(copies[1].0, true, Value::Null)
    );
    harness
        .recorder
        .respond_page("tree_refresh", &collapsed_tree());
    let (_, reveal) = harness.recorder.sent("tree_reveal")[0].clone();
    assert_eq!(
        server_string(&reveal, "path"),
        "/synthetic/src/main copy.rs"
    );
    let pasted = tree(vec![
        row(SOURCE_DIR, TreeEntryKind::Directory, 0, true),
        row(MAIN_FILE, TreeEntryKind::File, 1, false),
        row("/synthetic/src/main copy.rs", TreeEntryKind::File, 1, false),
        row(README_FILE, TreeEntryKind::File, 0, false),
    ]);
    harness.recorder.respond_page("tree_reveal", &pasted);
    harness.frame(Vec::new());
    assert_eq!(
        harness.explorer().selected.as_deref(),
        Some("/synthetic/src/main copy.rs")
    );
    assert!(harness.find(Role::Button, "main copy.rs").is_some());
}

#[test]
fn 붙여넣기_고유_이름_시도가_한도를_넘으면_마지막_오류만_알린다() {
    let mut recorder = Recorder::default();
    let key = main_key();
    finish_with_key(
        &mut recorder,
        &key,
        Request::Paste {
            key: key.clone(),
            request: paste_request(ClipboardMode::Copy, SOURCE_DIR),
            attempt: 0,
        },
    );
    let exists = destination_exists(MAIN_FILE);
    for attempt in 0..PASTE_ATTEMPT_LIMIT {
        let (seq, _) = recorder.sent("file_copy")[attempt].clone();
        assert!(recorder.server_response(seq, false, server_error(&exists)));
    }
    assert_eq!(recorder.sent("file_copy").len(), PASTE_ATTEMPT_LIMIT);
    assert_eq!(
        format!("{:?}", recorder.reported),
        format!("{:?}", vec![Rejected::Describe(exists)])
    );
}

#[test]
fn 잘라내기_붙여넣기는_file_rename과_경로_변경으로_옮기고_클립보드를_비운다() {
    let mut harness = Harness::loaded(&expanded_tree());
    let key = main_key();
    {
        let mut frame =
            harness
                .recorder
                .explorer
                .begin(&project(), ExplorerMount::Slot(&slot()), None, None);
        frame
            .slot
            .as_mut()
            .unwrap()
            .explorer
            .replace_clipboard(Some(paste_request(ClipboardMode::Cut, ROOT).entry));
        let _ = harness.recorder.explorer.finish(frame);
    }
    finish_with_key(
        &mut harness.recorder,
        &key,
        Request::Paste {
            key: key.clone(),
            request: paste_request(ClipboardMode::Cut, ROOT),
            attempt: 0,
        },
    );
    assert!(harness.recorder.sent("file_copy").is_empty());
    let (seq, args) = harness.recorder.sent("file_rename")[0].clone();
    assert_eq!(server_string(&args, "from"), MAIN_FILE);
    assert_eq!(server_string(&args, "to"), "/synthetic/main.rs");
    assert!(harness.recorder.server_response(seq, true, Value::Null));
    let (_, change) = harness.recorder.sent("layout_apply_path_change")[0].clone();
    assert_eq!(
        change["change"],
        json!({"kind": "renamed", "from": MAIN_FILE, "to": "/synthetic/main.rs"})
    );
    let moved = tree(vec![
        row(SOURCE_DIR, TreeEntryKind::Directory, 0, true),
        row("/synthetic/main.rs", TreeEntryKind::File, 0, false),
        row(README_FILE, TreeEntryKind::File, 0, false),
    ]);
    let dirs = answer_refreshes_in_turn(&mut harness.recorder, &moved);
    assert_eq!(dirs, vec![SOURCE_DIR.to_owned(), ROOT.to_owned()]);
    assert!(harness.explorer().clipboard().is_none());
    assert_eq!(
        harness.explorer().selected.as_deref(),
        Some("/synthetic/main.rs")
    );
}

#[test]
fn tree_rows_실패는_다시_요청하지_않고_루트_없음_화면에서_다시_열기를_보인다() {
    let mut harness = Harness::new(snapshot());
    harness.frame(Vec::new());
    let (seq, _) = harness.recorder.sent("tree_rows")[0].clone();
    let error = AppError::NotFound(ROOT.into());
    assert!(
        harness
            .recorder
            .server_response(seq, false, server_error(&error))
    );
    harness.frame(Vec::new());
    harness.frame(Vec::new());
    assert_eq!(harness.recorder.sent("tree_rows").len(), 1);
    assert!(harness.recorder.reported.is_empty());
    harness.click(
        Role::Button,
        &text("explorer.reopenProject"),
        PointerButton::Primary,
    );
    let closes = harness.recorder.sent("project_close");
    assert_eq!(closes.len(), 1);
    assert_eq!(
        serde_json::from_value::<ProjectId>(closes[0].1["projectId"].clone()).unwrap(),
        project()
    );
}

#[test]
fn 루트가_없는_프로젝트는_페이지가_있어도_루트_없음_화면을_보인다() {
    let mut snapshot = snapshot();
    snapshot.projects[0].root_missing = true;
    let mut harness = Harness::new(snapshot);
    harness.frame(Vec::new());
    harness
        .recorder
        .respond_page("tree_rows", &collapsed_tree());
    harness.frame(Vec::new());
    assert!(harness.find(Role::Button, "README.md").is_none());
    assert!(
        harness
            .find(Role::Button, &text("explorer.reopenProject"))
            .is_some()
    );
}

#[test]
fn 연결이_끊긴_뒤_다시_그리면_페이지를_유지한_채_tree_rows를_다시_읽는다() {
    let mut harness = Harness::loaded(&collapsed_tree());
    harness.recorder.explorer.disconnected();
    harness.frame(Vec::new());
    assert!(harness.find(Role::Button, "README.md").is_some());
    assert_eq!(harness.recorder.sent("tree_rows").len(), 2);
    harness.recorder.respond_page("tree_rows", &expanded_tree());
    harness.frame(Vec::new());
    harness.frame(Vec::new());
    assert!(harness.find(Role::Button, "main.rs").is_some());
    assert_eq!(harness.recorder.sent("tree_rows").len(), 2);
}

fn project_closed() -> String {
    json!({"projectId": project()}).to_string()
}

#[test]
fn 닫힌_프로젝트를_같은_id로_다시_열면_루트_없음_화면_없이_tree_rows를_다시_읽는다() {
    let mut harness = Harness::new(snapshot());
    harness.frame(Vec::new());
    let (seq, _) = harness.recorder.sent("tree_rows")[0].clone();
    let error = AppError::NotFound(ROOT.into());
    assert!(
        harness
            .recorder
            .server_response(seq, false, server_error(&error))
    );
    harness.frame(Vec::new());
    assert!(
        harness
            .find(Role::Button, &text("explorer.reopenProject"))
            .is_some()
    );
    deliver_event(&mut harness.recorder, "project:closed", &project_closed());
    assert!(harness.recorder.explorer.slot(&main_key()).is_none());
    harness.frame(Vec::new());
    assert_eq!(harness.recorder.sent("tree_rows").len(), 2);
    harness
        .recorder
        .respond_page("tree_rows", &collapsed_tree());
    harness.frame(Vec::new());
    assert!(harness.find(Role::Button, "README.md").is_some());
    assert!(
        harness
            .find(Role::Button, &text("explorer.reopenProject"))
            .is_none()
    );
}

#[test]
fn 프로젝트가_닫히면_그_slot의_실행_중_검색을_search_cancel로_멈춘다() {
    let mut recorder = Recorder::default();
    let started = start_search(&mut recorder, "search-panel-closed");
    deliver_event(&mut recorder, "project:closed", &project_closed());
    assert_cancelled(&recorder, &started.session);
    assert!(running_search(&mut recorder).is_none());
}

fn reveal_intent(path: &str, rename: bool) -> ShellIntent {
    ShellIntent::ExplorerSearch(
        taide_native_ui::intents::explorer_search::Intent::RevealInExplorer {
            project: project(),
            slot: slot(),
            path: path.into(),
            rename,
        },
    )
}

fn dispatch_intent(harness: &mut Harness, intent: ShellIntent) {
    let mut surfaces = RemoteSurfaces::new(
        &mut harness.recorder,
        &harness.snapshot,
        Some(locale()),
        &mut harness.state,
    );
    surfaces.dispatch(&harness.context, vec![intent]);
}

#[test]
fn 탐색기에서_보기_응답은_대상을_선택하고_rename이면_이름_변경을_연다() {
    let mut harness = Harness::loaded(&collapsed_tree());
    dispatch_intent(&mut harness, reveal_intent(MAIN_FILE, false));
    let (_, args) = harness.recorder.sent("tree_reveal")[0].clone();
    assert_eq!(server_string(&args, "path"), MAIN_FILE);
    harness
        .recorder
        .respond_page("tree_reveal", &expanded_tree());
    harness.frame(Vec::new());
    assert_eq!(harness.explorer().selected.as_deref(), Some(MAIN_FILE));
    assert!(harness.explorer().rename.is_none());
    dispatch_intent(&mut harness, reveal_intent(README_FILE, true));
    harness
        .recorder
        .respond_page("tree_reveal", &expanded_tree());
    harness.frame(Vec::new());
    let draft = harness.explorer().rename.as_ref().expect("rename draft");
    assert_eq!(draft.row.path, README_FILE);
}

#[test]
fn 이름_검증_오류와_툴바_설명은_tooltip으로_보인다() {
    let mut harness = Harness::loaded(&expanded_tree());
    harness.click(Role::Button, "main.rs", PointerButton::Primary);
    harness.new_file("main.rs");
    assert!(harness.recorder.sent("file_create").is_empty());
    let error = harness
        .explorer()
        .create
        .as_ref()
        .and_then(|draft| draft.input.error.clone())
        .expect("validation error");
    harness.frame(Vec::new());
    assert_eq!(harness.tooltip(), Some(error));
    harness.key(Key::Escape);
    let position = harness.center(Role::Button, &text("explorer.refresh"));
    for _ in 0..3 {
        harness.frame(vec![Event::PointerMoved(position)]);
    }
    assert_eq!(harness.tooltip(), Some(text("explorer.refresh")));
}

fn menu_tree() -> TreeRowPage {
    tree(vec![
        row(SOURCE_DIR, TreeEntryKind::Directory, 0, true),
        row(MAIN_FILE, TreeEntryKind::File, 1, false),
        row("/synthetic/logo.png", TreeEntryKind::File, 0, false),
        row("/synthetic/page.html", TreeEntryKind::File, 0, false),
        row(README_FILE, TreeEntryKind::File, 0, false),
    ])
}

#[test]
fn 행_메뉴의_경로_복사와_finder_터미널_분할_비교_기록_브라우저는_원본_동작으로_이어진다() {
    let mut harness = Harness::loaded(&menu_tree());
    harness.menu("main.rs", "explorer.copyPath");
    harness.menu("main.rs", "explorer.copyRelativePath");
    assert_eq!(
        harness.recorder.copied,
        vec![MAIN_FILE.to_owned(), "src/main.rs".to_owned()]
    );

    harness.menu("main.rs", "explorer.revealInFinder");
    let reveals = harness.recorder.sent("system_reveal_path");
    assert_eq!(server_string(&reveals[0].1, "path"), MAIN_FILE);

    harness.menu("page.html", "explorer.openInBrowser");
    let (seq, args) = harness.recorder.sent("system_open_in_browser")[0].clone();
    assert_eq!(server_string(&args, "path"), "/synthetic/page.html");
    let forbidden = AppError::Forbidden("system_open_in_browser".into());
    assert!(
        !harness
            .recorder
            .server_response(seq, false, server_error(&forbidden))
    );
    assert_eq!(
        format!("{:?}", harness.recorder.reported),
        format!("{:?}", vec![Rejected::Describe(forbidden)])
    );

    harness.menu("main.rs", "explorer.openInTerminal");
    let (_, args) = harness.recorder.sent("layout_open_tab")[0].clone();
    assert_eq!(
        serde_json::from_value::<TabKind>(args["kind"].clone()).unwrap(),
        TabKind::Terminal {
            session_id: String::new(),
            cwd: Some(SOURCE_DIR.into()),
        }
    );
    assert_eq!(server_string(&args, "title"), text("terminal.title"));
    assert!(!serde_json::from_value::<bool>(args["preview"].clone()).unwrap());
    assert!(
        serde_json::from_value::<Option<PaneId>>(args["target"].clone())
            .unwrap()
            .is_none()
    );

    harness.menu("main.rs", "explorer.openToTheSide");
    let (_, args) = harness.recorder.sent("layout_open_tab_in_split")[0].clone();
    assert_eq!(
        serde_json::from_value::<OpenTabInSplitRequest>(args["request"].clone()).unwrap(),
        OpenTabInSplitRequest {
            project_id: project(),
            target_pane: PaneId(PANE.into()),
            edge: DropEdge::Right,
            kind: TabKind::File {
                path: MAIN_FILE.into(),
            },
            title: "main.rs".into(),
            preview: false,
        }
    );

    harness.menu("main.rs", "explorer.selectForCompare");
    harness.menu("README.md", "explorer.compareWithSelected");
    let (_, args) = harness.recorder.sent("layout_open_tab")[1].clone();
    assert_eq!(
        serde_json::from_value::<TabKind>(args["kind"].clone()).unwrap(),
        TabKind::Diff {
            path: README_FILE.into(),
            staged: false,
            compare_with: Some(MAIN_FILE.into()),
            rev: None,
            parent_rev: None,
            before_path: None,
        }
    );
    assert_eq!(server_string(&args, "title"), "main.rs vs README.md");
    assert!(serde_json::from_value::<bool>(args["preview"].clone()).unwrap());

    harness.menu("main.rs", "git.fileHistory");
    assert_eq!(harness.recorder.sent("git_file_log").len(), 1);

    harness.menu("logo.png", "explorer.openWith");
    harness.click(
        Role::MenuItem,
        &text("explorer.openWithEditor"),
        PointerButton::Primary,
    );
    assert_eq!(
        harness.recorder.reopened_with,
        vec![("/synthetic/logo.png".to_owned(), false)]
    );
    assert_eq!(
        harness.recorder.opened.last(),
        Some(&(
            project(),
            "/synthetic/logo.png".to_owned(),
            "logo.png".to_owned(),
            false
        ))
    );
}

const SEARCH_OWNER: &str = "remote";

fn search_query() -> SearchQuery {
    serde_json::from_value(json!({"text": "needle"})).unwrap()
}

fn search_batch() -> SearchFileMatches {
    SearchFileMatches {
        path: "/synthetic/src/main.rs".into(),
        matches: vec![SearchLineMatch {
            line: 1,
            column: 1,
            preview: "needle".into(),
            match_start: 0,
            match_end: 6,
            before: Vec::new(),
            after: Vec::new(),
        }],
    }
}

struct StartedSearch {
    session: Session,
    generation: u64,
    streams: Arc<Streams>,
}

fn start_search(recorder: &mut Recorder, session_id: &str) -> StartedSearch {
    let snapshot = snapshot();
    let project = project();
    let slot = slot();
    let mount = ExplorerMount::Slot(&slot);
    let context = Context::default();
    let mut state = RemoteState::default();
    let session = Session {
        owner: SEARCH_OWNER.into(),
        id: session_id.into(),
    };
    let mut surfaces = RemoteSurfaces::new(recorder, &snapshot, None, &mut state);
    let mut frame = surfaces.begin_explorer(&project, mount);
    let streams = Arc::clone(&frame.streams);
    let mut panel = Panel::editor(session.clone(), &search_query());
    let run = panel.auto_run(&streams, None).unwrap();
    let generation = run.generation;
    let slot_state = frame.slot.as_mut().unwrap();
    slot_state.sidebar.view = View::Search;
    slot_state.search = Some(panel);
    frame.push(Request::SearchRun {
        project: project.clone(),
        run,
    });
    surfaces.finish_explorer(&context, &project, mount, frame);
    StartedSearch {
        session,
        generation,
        streams,
    }
}

fn next_frame(recorder: &mut Recorder, view: View, discard: bool) {
    let snapshot = snapshot();
    let project = project();
    let slot = slot();
    let mount = ExplorerMount::Slot(&slot);
    let context = Context::default();
    let mut state = RemoteState::default();
    let mut surfaces = RemoteSurfaces::new(recorder, &snapshot, None, &mut state);
    let mut frame = surfaces.begin_explorer(&project, mount);
    frame.slot.as_mut().unwrap().sidebar.view = view;
    if discard {
        surfaces.discard_explorer(&project, mount, frame);
    } else {
        surfaces.finish_explorer(&context, &project, mount, frame);
    }
}

fn running_search(recorder: &mut Recorder) -> Option<Session> {
    let project = project();
    let slot = slot();
    let frame = recorder
        .explorer
        .begin(&project, ExplorerMount::Slot(&slot), None, None);
    let running = frame
        .slot
        .as_ref()
        .and_then(|slot| slot.search.as_ref())
        .and_then(Panel::running_session);
    let _ = recorder.explorer.finish(frame);
    running
}

fn server_channel_id(argument: &Value) -> u32 {
    argument
        .as_str()
        .and_then(|raw| raw.strip_prefix(REMOTE_CHANNEL_PREFIX))
        .and_then(|id| id.parse().ok())
        .expect("server parses onMatch")
}

fn last_search_run(recorder: &Recorder, session: &Session) -> (u32, u32) {
    let (seq, args) = recorder.sent("search_run").pop().expect("search_run sent");
    assert_eq!(
        serde_json::from_value::<ProjectId>(args["projectId"].clone()).unwrap(),
        project()
    );
    assert_eq!(
        serde_json::from_value::<String>(args["owner"].clone()).unwrap(),
        session.owner
    );
    assert_eq!(
        serde_json::from_value::<String>(args["sessionId"].clone()).unwrap(),
        session.id
    );
    assert_eq!(
        serde_json::from_value::<SearchQuery>(args["query"].clone()).unwrap(),
        search_query()
    );
    (seq, server_channel_id(&args["onMatch"]))
}

fn assert_cancelled(recorder: &Recorder, session: &Session) {
    let cancels = recorder.sent("search_cancel");
    assert_eq!(cancels.len(), 1);
    let args = &cancels[0].1;
    assert_eq!(
        serde_json::from_value::<String>(args["owner"].clone()).unwrap(),
        session.owner
    );
    assert_eq!(
        serde_json::from_value::<String>(args["sessionId"].clone()).unwrap(),
        session.id
    );
}

#[test]
fn search_run_onmatch는_셸_채널_레지스트리_id이고_서버_batch는_검색_스트림에_쌓인다() {
    let mut recorder = Recorder::default();
    let started = start_search(&mut recorder, "search-panel-e1");
    let (_, channel) = last_search_run(&recorder, &started.session);
    recorder.server_search_batch(channel, 0, &search_batch());
    assert!(!started.streams.has(&started.session, started.generation));
    recorder
        .explorer
        .flush_search_channels(&mut recorder.channels);
    assert!(started.streams.has(&started.session, started.generation));
    let batches = started.streams.take(&started.session, started.generation);
    assert_eq!(batches, vec![search_batch()]);
}

#[test]
fn 두_번째_검색의_채널_end는_먼저_연_다른_구독을_끝내지_않는다() {
    let mut recorder = Recorder::default();
    let terminal = recorder.channels.open().unwrap();
    let first = start_search(&mut recorder, "search-panel-e2a");
    let (_, first_channel) = last_search_run(&recorder, &first.session);
    let second = start_search(&mut recorder, "search-panel-e2b");
    let (_, second_channel) = last_search_run(&recorder, &second.session);
    assert_ne!(first_channel, terminal.id().get());
    assert_ne!(second_channel, terminal.id().get());
    assert_ne!(second_channel, first_channel);
    recorder.server_channel_end(second_channel, 0);
    assert!(recorder.channels.is_open(terminal.id()));
}

#[test]
fn search_run_응답은_먼저_온_batch를_반영하고_패널을_완료한다() {
    let mut recorder = Recorder::default();
    let started = start_search(&mut recorder, "search-panel-e3");
    let (seq, channel) = last_search_run(&recorder, &started.session);
    recorder.server_search_batch(channel, 0, &search_batch());
    assert!(recorder.server_channel_end(channel, 1));
    recorder
        .explorer
        .flush_search_channels(&mut recorder.channels);
    assert!(started.streams.has(&started.session, started.generation));
    assert_eq!(running_search(&mut recorder), Some(started.session.clone()));

    assert!(recorder.server_response(seq, true, json!(1)));
    assert_eq!(running_search(&mut recorder), None);
    assert!(!started.streams.has(&started.session, started.generation));
    assert!(recorder.explorer.take_search_failures().is_empty());
    assert!(!recorder.server_channel_end(channel, 1));
}

#[test]
fn search_run_실패_응답은_패널을_실패로_두고_오류를_보고한다() {
    let mut recorder = Recorder::default();
    let started = start_search(&mut recorder, "search-panel-e6");
    let (seq, _) = last_search_run(&recorder, &started.session);
    let error =
        serde_json::to_value(AppError::InvalidArgument("regex parse error".into())).unwrap();
    assert!(recorder.server_response(seq, false, error.clone()));
    assert_eq!(running_search(&mut recorder), None);
    let failures = recorder.explorer.take_search_failures();
    assert_eq!(failures.len(), 1);
    assert_eq!(serde_json::to_value(&failures[0]).unwrap(), error);
}

#[test]
fn 연결이_끊기면_대기_중_검색을_원격_끊김_오류로_끝내고_검색_채널을_잊는다() {
    let mut recorder = Recorder::default();
    let started = start_search(&mut recorder, "search-panel-e7");
    let (_, channel) = last_search_run(&recorder, &started.session);
    recorder.explorer.disconnected();
    assert_eq!(running_search(&mut recorder), None);
    let failures = recorder.explorer.take_search_failures();
    assert_eq!(failures.len(), 1);
    assert_eq!(
        serde_json::to_value(&failures[0]).unwrap(),
        json!({
            "code": "Localized",
            "message": {
                "kind": "Internal",
                "key": "error.remote.disconnected",
                "args": {},
                "fallback": "The remote connection was lost",
            },
        })
    );
    recorder.server_search_batch(channel, 0, &search_batch());
    recorder
        .explorer
        .flush_search_channels(&mut recorder.channels);
    assert!(!started.streams.has(&started.session, started.generation));
}

#[test]
fn 채널을_열_수_없으면_search_run을_보내지_않고_검색을_실패로_끝낸다() {
    struct Exhausted(Recorder);

    impl RemoteActions for Exhausted {
        fn invoke(&mut self, command: &str, args: Value) -> Result<u32, InvokeError> {
            self.0.invoke(command, args)
        }

        fn notify_error(&mut self, _: AppError) {}

        fn toast_info(&mut self, _: String) {}

        fn open_keybindings(&mut self, _: &Context) -> bool {
            true
        }

        fn show_tab(&mut self, _: &mut Ui, _: &ProjectId, _: &PaneId, _: &Tab) -> bool {
            true
        }

        fn explorer_ui(&mut self) -> Option<&mut ExplorerUi> {
            Some(&mut self.0.explorer)
        }
    }

    let mut exhausted = Exhausted(Recorder::default());
    let snapshot = snapshot();
    let project = project();
    let slot = slot();
    let mount = ExplorerMount::Slot(&slot);
    let context = Context::default();
    let mut state = RemoteState::default();
    let session = Session {
        owner: SEARCH_OWNER.into(),
        id: "search-panel-e8".into(),
    };
    {
        let mut surfaces = RemoteSurfaces::new(&mut exhausted, &snapshot, None, &mut state);
        let mut frame = surfaces.begin_explorer(&project, mount);
        let mut panel = Panel::editor(session.clone(), &search_query());
        let run = panel.auto_run(&frame.streams, None).unwrap();
        let slot_state = frame.slot.as_mut().unwrap();
        slot_state.sidebar.view = View::Search;
        slot_state.search = Some(panel);
        frame.push(Request::SearchRun {
            project: project.clone(),
            run,
        });
        surfaces.finish_explorer(&context, &project, mount, frame);
    }
    assert!(exhausted.0.sent("search_run").is_empty());
    assert_eq!(running_search(&mut exhausted.0), None);
    assert_eq!(exhausted.0.explorer.take_search_failures().len(), 1);
}

#[test]
fn search_view를_떠나면_실행_중_검색을_search_cancel로_멈춘다() {
    let mut recorder = Recorder::default();
    let started = start_search(&mut recorder, "search-panel-e4");
    let (_, channel) = last_search_run(&recorder, &started.session);
    recorder.server_search_batch(channel, 0, &search_batch());
    recorder
        .explorer
        .flush_search_channels(&mut recorder.channels);
    assert!(started.streams.has(&started.session, started.generation));
    next_frame(&mut recorder, View::Files, false);
    assert_cancelled(&recorder, &started.session);
    assert!(!started.streams.has(&started.session, started.generation));
    recorder.server_search_batch(channel, 1, &search_batch());
    recorder
        .explorer
        .flush_search_channels(&mut recorder.channels);
    assert!(!started.streams.has(&started.session, started.generation));
}

#[test]
fn slot_폐기는_실행_중_검색을_search_cancel로_멈춘다() {
    let mut recorder = Recorder::default();
    let started = start_search(&mut recorder, "search-panel-e5");
    next_frame(&mut recorder, View::Search, true);
    assert_cancelled(&recorder, &started.session);
}

#[test]
fn 보낼_수_없는_search_cancel은_원본처럼_알리지_않는다() {
    for (session_id, view, discard) in [
        ("search-panel-e9a", View::Files, false),
        ("search-panel-e9b", View::Search, true),
    ] {
        let mut recorder = Recorder::default();
        start_search(&mut recorder, session_id);
        recorder.client.dispose();
        next_frame(&mut recorder, view, discard);
        assert!(recorder.sent("search_cancel").is_empty());
        assert!(recorder.notified.is_empty(), "{:?}", recorder.notified);
        assert!(recorder.reported.is_empty(), "{:?}", recorder.reported);
    }
}

const SEARCH_TERM: &str = "needle";
const REPLACEMENT: &str = "pin";
const MATCH_LINE: u32 = 12;
const MATCH_COLUMN: u32 = 9;
const MATCH_PREVIEW: &str = "let a = needle;";
const MATCH_START: u32 = 8;
const MATCH_END: u32 = 14;
const MATCH_TAB: &str = "tab-match";
const BINARY_FILE: &str = "/synthetic/logo.png";

fn search_intent(replace: bool) -> ShellIntent {
    ShellIntent::ExplorerSearch(
        taide_native_ui::intents::explorer_search::Intent::OpenSearch {
            project: project(),
            slot: slot(),
            replace,
        },
    )
}

fn match_batch() -> SearchFileMatches {
    SearchFileMatches {
        path: MAIN_FILE.into(),
        matches: vec![SearchLineMatch {
            line: MATCH_LINE,
            column: MATCH_COLUMN,
            preview: MATCH_PREVIEW.into(),
            match_start: MATCH_START,
            match_end: MATCH_END,
            before: Vec::new(),
            after: Vec::new(),
        }],
    }
}

fn match_label() -> String {
    format!("{MATCH_LINE} {MATCH_PREVIEW}")
}

fn replaced_result() -> SearchReplaceResult {
    SearchReplaceResult {
        changed_files: 1,
        replaced_matches: 1,
        skipped: vec![ReplaceSkippedFile {
            path: BINARY_FILE.into(),
            reason: ReplaceSkipReason::Binary,
        }],
        skipped_count: 1,
    }
}

fn confirm_replace_all(harness: &mut Harness) {
    harness.click(
        Role::Button,
        &text("search.replaceToggle"),
        PointerButton::Primary,
    );
    harness.click(
        Role::TextInput,
        &text("search.replacePlaceholder"),
        PointerButton::Primary,
    );
    harness.type_text(REPLACEMENT);
    harness.click(
        Role::Button,
        &text("search.replaceAll"),
        PointerButton::Primary,
    );
    harness.click(
        Role::Button,
        &text("common.confirm"),
        PointerButton::Primary,
    );
}

fn opened_layout(path: &str) -> ProjectLayout {
    let mut layout = snapshot().layouts.remove(&project()).unwrap();
    let PaneNode::Leaf { tabs, active, .. } = &mut layout.root else {
        panic!("leaf");
    };
    tabs.push(Tab {
        id: TabId(MATCH_TAB.into()),
        kind: TabKind::File { path: path.into() },
        title: path.rsplit('/').next().unwrap().into(),
        pinned: false,
        preview: true,
        dirty: false,
        view_state: None,
    });
    *active = Some(TabId(MATCH_TAB.into()));
    layout.revision += 1;
    layout
}

#[test]
fn 바꾸기_완료_응답은_버튼을_다시_켜고_요약과_건너뛴_파일_경고를_띄우며_바꾼_질의를_다시_검색한다()
{
    let mut harness = Harness::manual_search(&[]);
    harness.open_search(false);
    let ran = harness.search_for(SEARCH_TERM);
    harness.answer_search(&match_batch());
    confirm_replace_all(&mut harness);
    let (seq, args) = harness
        .recorder
        .sent("search_replace")
        .pop()
        .expect("search_replace");
    assert_eq!(
        serde_json::from_value::<ProjectId>(args["projectId"].clone()).unwrap(),
        project()
    );
    assert_eq!(
        serde_json::from_value::<SearchQuery>(args["query"].clone()).unwrap(),
        ran
    );
    assert_eq!(server_string(&args, "replacement"), REPLACEMENT);
    assert_eq!(
        serde_json::from_value::<Option<Vec<String>>>(args["paths"].clone()).unwrap(),
        Some(vec![MAIN_FILE.to_owned()])
    );
    assert!(harness.search_panel().is_replacing());
    let runs = harness.recorder.sent("search_run").len();

    let result = replaced_result();
    let payload = serde_json::to_value(&result).unwrap();
    assert!(harness.recorder.server_response(seq, true, payload));
    assert!(!harness.search_panel().is_replacing());
    harness.frame(Vec::new());
    let summary = presentation::message(
        &locale(),
        "search.replaceDone",
        &[("files", "1"), ("matches", "1")],
    );
    assert_eq!(harness.recorder.successes, vec![summary]);
    let report = taide_native_ui::search_panel::skip_report(&result, &locale()).unwrap();
    assert_eq!(
        report.title,
        presentation::message(&locale(), "search.replaceSkipped", &[("count", "1")])
    );
    assert_eq!(
        harness.recorder.warnings,
        vec![(report.title, report.description)]
    );
    let reruns = harness.recorder.sent("search_run");
    assert_eq!(reruns.len(), runs + 1);
    assert_eq!(
        serde_json::from_value::<SearchQuery>(reruns[runs].1["query"].clone()).unwrap(),
        ran
    );
    assert_eq!(harness.recorder.sent("settings_update").len(), 1);
    harness.answer_search(&match_batch());
    assert!(harness.is_enabled(Role::Button, &text("search.replaceAll")));
}

#[test]
fn 서버가_거부한_바꾸기는_오류_toast만_남기고_버튼을_다시_켜며_다시_검색하지_않는다() {
    let mut harness = Harness::manual_search(&[]);
    harness.open_search(false);
    harness.search_for(SEARCH_TERM);
    harness.answer_search(&match_batch());
    confirm_replace_all(&mut harness);
    let (seq, _) = harness.recorder.sent("search_replace").pop().unwrap();
    let runs = harness.recorder.sent("search_run").len();
    let error = AppError::InvalidArgument("regex parse error".into());
    assert!(
        harness
            .recorder
            .server_response(seq, false, server_error(&error))
    );
    harness.frame(Vec::new());
    assert!(!harness.search_panel().is_replacing());
    assert!(harness.is_enabled(Role::Button, &text("search.replaceAll")));
    assert_eq!(harness.recorder.sent("search_run").len(), runs);
    assert!(harness.recorder.successes.is_empty());
    assert_eq!(
        format!("{:?}", harness.recorder.reported),
        format!("{:?}", vec![Rejected::Describe(error)])
    );
}

#[test]
fn 검색_결과_행은_preview_탭으로_열고_연_탭에_매치_위치를_남긴다() {
    let mut harness = Harness::manual_search(&[]);
    harness.open_search(false);
    harness.search_for(SEARCH_TERM);
    harness.answer_search(&match_batch());
    harness.click(Role::Button, &match_label(), PointerButton::Primary);
    let (seq, args) = harness
        .recorder
        .sent("layout_open_tab")
        .pop()
        .expect("layout_open_tab");
    assert_eq!(
        serde_json::from_value::<TabKind>(args["kind"].clone()).unwrap(),
        TabKind::File {
            path: MAIN_FILE.into()
        }
    );
    assert_eq!(server_string(&args, "title"), "main.rs");
    assert_eq!(
        serde_json::from_value::<Option<PaneId>>(args["target"].clone()).unwrap(),
        None
    );
    assert!(serde_json::from_value::<bool>(args["preview"].clone()).unwrap());
    let layout = serde_json::to_value(opened_layout(MAIN_FILE)).unwrap();
    assert!(harness.recorder.server_response(seq, true, layout));
    let tab = TabId(MATCH_TAB.into());
    assert_eq!(
        harness
            .recorder
            .explorer
            .take_search_reveal(&tab, README_FILE),
        None
    );
    assert_eq!(
        harness
            .recorder
            .explorer
            .take_search_reveal(&tab, MAIN_FILE),
        Some(SearchReveal {
            path: MAIN_FILE.into(),
            line: MATCH_LINE,
            column: MATCH_COLUMN,
        })
    );
    assert_eq!(
        harness
            .recorder
            .explorer
            .take_search_reveal(&tab, MAIN_FILE),
        None
    );
}

#[test]
fn 다른_파일이_활성인_열기_응답은_매치_위치를_남기지_않는다() {
    let mut harness = Harness::manual_search(&[]);
    harness.open_search(false);
    harness.search_for(SEARCH_TERM);
    harness.answer_search(&match_batch());
    harness.click(Role::Button, &match_label(), PointerButton::Primary);
    let (seq, _) = harness.recorder.sent("layout_open_tab").pop().unwrap();
    let layout = serde_json::to_value(opened_layout(README_FILE)).unwrap();
    assert!(harness.recorder.server_response(seq, true, layout));
    let tab = TabId(MATCH_TAB.into());
    assert_eq!(
        harness
            .recorder
            .explorer
            .take_search_reveal(&tab, README_FILE),
        None
    );
    assert_eq!(
        harness
            .recorder
            .explorer
            .take_search_reveal(&tab, MAIN_FILE),
        None
    );
}

#[test]
fn 매치_위치_reveal은_utf16_열의_caret과_가운데_스크롤_요청을_남긴다() {
    const BYTE_LIMIT: usize = 4096;
    let text = format!(
        "{}let 😀 = needle;\n",
        "line\n".repeat(usize::try_from(MATCH_LINE).unwrap() - 1)
    );
    let mut store = EditorStore::new(EditorLimits {
        max_documents: 1,
        max_views: 1,
        max_undo_groups: 1,
        max_document_bytes: BYTE_LIMIT,
    })
    .unwrap();
    let tab = TabId(MATCH_TAB.into());
    let document = store
        .open_untitled(tab.clone(), &text, "rust".into())
        .unwrap();
    let view = store
        .attach_view(
            ViewKey {
                window: "remote".into(),
                pane: PaneId(PANE.into()),
                tab,
            },
            document,
        )
        .unwrap();
    let reveal = SearchReveal {
        path: MAIN_FILE.into(),
        line: MATCH_LINE,
        column: MATCH_COLUMN + 1,
    };
    reveal_search_match(&mut store, view, &reveal).unwrap();
    let expected = text.find("needle").unwrap();
    let selection = &store.views().get(view).unwrap().selection;
    assert_eq!(selection.selections[selection.primary].head, expected);
    assert_eq!(selection.selections[selection.primary].anchor, expected);
    let requested = store.take_selection_reveal(view).unwrap().unwrap();
    assert_eq!(requested.bytes, expected..expected);
    assert!(requested.center_if_outside);
}

#[test]
fn 바꾸기_검색은_replace_입력을_펼치고_폴더에서_찾기는_범위를_싣고_범위_해제는_다음_검색에서_뺀다()
{
    let mut harness = Harness::manual_search(&[]);
    harness.open_search(true);
    let toggle = harness
        .find(Role::Button, &text("search.replaceToggle"))
        .expect("replace toggle");
    assert_eq!(toggle.toggled(), Some(Toggled::True));
    assert!(
        harness
            .find(Role::TextInput, &text("search.replacePlaceholder"))
            .is_some()
    );

    let mut harness = Harness::manual_search(&[]);
    harness.click(Role::Button, "src", PointerButton::Primary);
    harness.menu("src", "explorer.findInFolder");
    harness.frame(Vec::new());
    assert_eq!(
        harness
            .recorder
            .explorer
            .slot(&main_key())
            .unwrap()
            .sidebar
            .view,
        View::Search
    );
    let scoped = harness.search_for(SEARCH_TERM);
    assert_eq!(scoped.scope_dir.as_deref(), Some("src"));
    harness.answer_search(&match_batch());
    harness.click(
        Role::Button,
        &text("search.clearScope"),
        PointerButton::Primary,
    );
    harness.click(
        Role::TextInput,
        &text("search.placeholder"),
        PointerButton::Primary,
    );
    harness.key(Key::Enter);
    let (_, args) = harness.recorder.sent("search_run").pop().unwrap();
    let unscoped = serde_json::from_value::<SearchQuery>(args["query"].clone()).unwrap();
    assert_eq!(unscoped.scope_dir, None);
    assert_eq!(unscoped.text, SEARCH_TERM);
}

#[test]
fn 검색_패널_버튼_설명은_tooltip으로_보인다() {
    let mut harness = Harness::manual_search(&[]);
    harness.open_search(false);
    let position = harness.center(Role::Button, &text("search.replaceToggle"));
    for _ in 0..3 {
        harness.frame(vec![Event::PointerMoved(position)]);
    }
    assert_eq!(harness.tooltip(), Some(text("search.replaceToggle")));
}

#[test]
fn 기본_설정은_입력만으로_검색하고_최근_검색_기록은_남기지_않는다() {
    let mut harness = Harness::loaded(&collapsed_tree());
    harness.open_search(false);
    harness.type_text(SEARCH_TERM);
    harness.frame(Vec::new());
    harness.frame(Vec::new());
    let runs = harness.recorder.sent("search_run");
    assert_eq!(runs.len(), 1);
    let query = serde_json::from_value::<SearchQuery>(runs[0].1["query"].clone()).unwrap();
    assert_eq!(query.text, SEARCH_TERM);
    assert!(harness.recorder.sent("settings_update").is_empty());
}

#[test]
fn enter_검색은_최근_검색을_settings_update로_저장하고_기록_메뉴에_보이며_실패는_설정_저장_오류로_알린다()
 {
    let mut harness = Harness::manual_search(&["older"]);
    harness.open_search(false);
    assert!(harness.is_enabled(Role::Button, &text("search.recentSearches")));
    harness.type_text(SEARCH_TERM);
    harness.frame(Vec::new());
    harness.frame(Vec::new());
    assert!(harness.recorder.sent("search_run").is_empty());
    harness.key(Key::Enter);
    let (seq, args) = harness.recorder.sent("settings_update")[0].clone();
    let patch = serde_json::from_value::<SettingsPatch>(args["patch"].clone()).unwrap();
    assert_eq!(
        patch.recent_searches,
        Some(vec![SEARCH_TERM.to_owned(), "older".to_owned()])
    );
    assert_eq!(harness.recorder.sent("search_run").len(), 1);
    let error = AppError::Io("settings write failed".into());
    assert!(
        harness
            .recorder
            .server_response(seq, false, server_error(&error))
    );
    harness.frame(Vec::new());
    assert_eq!(
        serde_json::to_value(&harness.recorder.settings_failures).unwrap(),
        json!([server_error(&error)])
    );
}

#[test]
fn 검색_에디터_열기_제목은_검색어이고_빈_검색어는_원본_카탈로그_제목이다() {
    let mut harness = Harness::manual_search(&[]);
    harness.open_search(false);
    harness.click(
        Role::Button,
        &text("searchEditor.title"),
        PointerButton::Primary,
    );
    harness.click(
        Role::TextInput,
        &text("search.placeholder"),
        PointerButton::Primary,
    );
    harness.type_text(SEARCH_TERM);
    harness.click(
        Role::Button,
        &text("searchEditor.title"),
        PointerButton::Primary,
    );
    let opens = harness.recorder.sent("layout_open_tab");
    assert_eq!(opens.len(), 2);
    assert_eq!(
        server_string(&opens[0].1, "title"),
        text("searchEditor.title")
    );
    assert_eq!(server_string(&opens[1].1, "title"), SEARCH_TERM);
    let TabKind::SearchEditor { query } =
        serde_json::from_value::<TabKind>(opens[1].1["kind"].clone()).unwrap()
    else {
        panic!("search editor kind");
    };
    assert_eq!(query.text, SEARCH_TERM);
    assert!(!serde_json::from_value::<bool>(opens[1].1["preview"].clone()).unwrap());
}
