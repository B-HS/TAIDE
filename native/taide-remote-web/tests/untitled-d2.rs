use std::cell::Cell;
use std::time::Duration;

use egui::{Color32, Event, FontId, Key, Modifiers};
use serde_json::{Value, json};
use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile, UntitledMirrorEntry};
use taide_model::ids::{PaneId, ProjectId, TabId};
use taide_model::locale::ResolvedLocale;
use taide_native_editor::document::EditorError;
use taide_native_editor::editing::{line_content_range, type_text};
use taide_native_editor::save_cleanup::CleanupFlags;
use taide_native_editor::store::EditorLimits;
use taide_native_editor::view::{ScrollPosition, Selection, SelectionSet, ViewId, ViewKey};
use taide_native_ui::conflict_banner::BannerAppearance;
use taide_native_ui::editor_surface::{
    EditorAppearance, EditorPresentation, FoldControl, NativeEditor,
};
use taide_remote_web::ResponsePayload;
use taide_remote_web::dirty::{DirtyState, DirtyUpdate};
use taide_remote_web::files::{
    FileEvent, FileState, FileSurface, FileSurfaceOutput, FileViews, convert_untitled_call,
    prune_mirrors_call, prune_untitled_mirrors_call,
};
use taide_remote_web::mirror_writes::{MirrorFlushStatus, MirrorWrites, UNTITLED_MIRROR_DEBOUNCE};
use taide_remote_web::mirrors::{MirrorState, UntitledMirror};
use taide_remote_web::shell::Call;
use taide_remote_wire::client::{Client, Delivery};
use taide_remote_wire::protocol::response_frame;

const NATIVE_WRITTEN: &str =
    include_str!("../../../crates/taide-runtime/tests/fixtures/native-written-v1.json");
const FOLD_BODY_TEXT: &str = "header\r\n  alpha\r\n  middle\r\n  omega\r\nend";
const FOLD_BODY_END_LINE: usize = 3;
const HEADER_END: usize = 6;
const PREVIOUS_X: f32 = 24.0;
const PREVIOUS_Y: f32 = 12.0;
const VIEW_STATE_PATH: &str = "/synthetic/view-state.txt";
const PATH: &str = "/synthetic/root/a.ts";
const OTHER_PATH: &str = "/synthetic/root/b.ts";
const OPEN_SEQ: u32 = 700;
const FONT_SIZE: f32 = 13.0;
const LINE_HEIGHT: f32 = 20.0;
const PADDING: f32 = 8.0;
const SURFACE_WIDTH: f32 = 900.0;
const SURFACE_HEIGHT: f32 = 500.0;
const MONACO_FIRST_LINE: u64 = 3;
const MONACO_DELTA_TOP: f32 = -4.0;

fn limits() -> EditorLimits {
    EditorLimits {
        max_documents: 4,
        max_views: 4,
        max_undo_groups: 8,
        max_document_bytes: 4096,
    }
}

fn key(tab: &TabId) -> ViewKey {
    ViewKey {
        window: "remote".into(),
        pane: PaneId::new(),
        tab: tab.clone(),
    }
}

fn moved(from: &ViewKey) -> ViewKey {
    ViewKey {
        window: from.window.clone(),
        pane: PaneId::new(),
        tab: from.tab.clone(),
    }
}

struct Server {
    client: Client,
}

impl Server {
    fn new() -> Self {
        let mut client = Client::new();
        let connection = client.connection();
        client.opened(connection).unwrap();
        Self { client }
    }

    fn send(&mut self, call: &Call) -> u32 {
        self.client
            .invoke(call.command, call.args.clone())
            .unwrap()
            .seq
    }

    fn respond(&mut self, seq: u32, payload: Value) -> Result<ResponsePayload, Value> {
        let connection = self.client.connection();
        match self
            .client
            .text(connection, &response_frame(seq, true, payload))
            .unwrap()
        {
            Delivery::Response { result, .. } => result,
            other => panic!("{other:?}"),
        }
    }
}

fn opened_file(path: &str, content: &str, tier: FileSizeTier, read_only: bool) -> OpenedFile {
    OpenedFile {
        path: path.into(),
        content: content.into(),
        language_id: "typescript".into(),
        byte_size: content.len().try_into().unwrap(),
        line_count: content.lines().count().try_into().unwrap(),
        tier,
        read_only,
        encoding_lossy: false,
        modified_ms: 1.0,
        editor_config: EditorConfigOptions::default(),
    }
}

fn load(views: &mut FileViews, key: &ViewKey, file: OpenedFile, seq: u32) -> ViewId {
    let path = file.path.clone();
    views.bind(key.clone(), &path).unwrap();
    views.read_sent(path, seq);
    assert!(views.response(
        seq,
        &Ok(ResponsePayload::Json(serde_json::to_value(file).unwrap()))
    ));
    views.view(key).unwrap()
}

fn native_written() -> Value {
    serde_json::from_str(NATIVE_WRITTEN).unwrap()
}

fn desktop_view_state() -> String {
    native_written()["layout"]["root"]["tabs"][0]["viewState"]
        .as_str()
        .unwrap()
        .to_owned()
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

fn locale() -> ResolvedLocale {
    serde_json::from_value(json!({"id":"ko","name":"synthetic","messages":{}})).unwrap()
}

fn banner() -> BannerAppearance {
    BannerAppearance {
        error: Color32::RED,
        warning: Color32::YELLOW,
    }
}

fn frame(
    context: &egui::Context,
    views: &mut FileViews,
    key: &ViewKey,
    presentation: &EditorPresentation,
    save_cleanup: Option<CleanupFlags>,
    paint: &mut dyn FnMut(FoldControl),
    events: Vec<Event>,
) -> FileSurfaceOutput {
    let editor = native_editor();
    let locale = locale();
    let banner = banner();
    let mut surface = None;
    let mut fold_controls = |_: &egui::Ui, control: FoldControl| paint(control);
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
            surface = Some(
                views
                    .show_surface(
                        ui,
                        key,
                        FileSurface {
                            editor: &editor,
                            presentation,
                            tokens: None,
                            completion: None,
                            locations: None,
                            location_keymap: None,
                            fold_controls: Some(&mut fold_controls),
                            save_cleanup,
                            locale: &locale,
                            banner: &banner,
                        },
                        true,
                    )
                    .unwrap(),
            );
        },
    );
    output.textures_delta.clear();
    surface.unwrap()
}

fn read_untitled_mirrors(
    server: &mut Server,
    mirrors: &mut MirrorState,
    project: &ProjectId,
    entries: &[UntitledMirrorEntry],
) {
    assert_eq!(mirrors.next_untitled_reads(), vec![project.clone()]);
    let call = MirrorState::untitled_read_call(project);
    assert_eq!(call.command, "file_list_untitled_mirrors");
    let requested: ProjectId = serde_json::from_value(call.args["projectId"].clone()).unwrap();
    assert_eq!(&requested, project);
    let seq = server.send(&call);
    mirrors.untitled_sent(project.clone(), seq);
    assert!(mirrors.next_untitled_reads().is_empty());
    let result = server.respond(seq, serde_json::to_value(entries).unwrap());
    assert!(mirrors.response(seq, &result));
}

#[test]
fn untitled_바인딩은_초안을_복원하고_같은_탭의_뷰를_재사용한다() {
    let mut files = FileViews::new(limits()).unwrap();
    let project = ProjectId::new();
    let tab = TabId::new();
    let view_key = key(&tab);
    let view = files
        .bind_untitled(
            project.clone(),
            view_key.clone(),
            tab.clone(),
            Some("hello"),
        )
        .unwrap();
    assert_eq!(files.untitled_content(&tab).as_deref(), Some("hello"));
    let again = files
        .bind_untitled(project, view_key, tab.clone(), Some("ignored"))
        .unwrap();
    assert_eq!(view, again);
    assert_eq!(files.untitled_content(&tab).as_deref(), Some("hello"));
}

#[test]
fn untitled_미러_읽기와_쓰기는_명령_인자와_목록을_보존한다() {
    let mut server = Server::new();
    let mut mirrors = MirrorState::default();
    let project = ProjectId::new();
    let tab = TabId::new();
    mirrors.request_untitled(project.clone());
    let entries = vec![UntitledMirrorEntry {
        tab_id: tab.clone(),
        content: "draft".into(),
        saved_at_ms: 1.0,
    }];
    read_untitled_mirrors(&mut server, &mut mirrors, &project, &entries);
    let expected = vec![UntitledMirror {
        tab_id: tab.clone(),
        content: "draft".into(),
        saved_at_ms: 1.0,
    }];
    assert_eq!(
        mirrors.untitled_mirrors(&project),
        Some(expected.as_slice())
    );
    mirrors.record_untitled_write(&project, expected[0].clone());
    assert_eq!(mirrors.untitled_mirrors(&project).unwrap().len(), 1);
    mirrors.settle_untitled(&project, &tab);
    assert!(mirrors.untitled_mirrors(&project).unwrap().is_empty());
}

#[test]
fn poll이_보낸_untitled_목록_읽기의_서버_응답은_mirror_response가_받아_초안을_연다() {
    let mut server = Server::new();
    let mut mirrors = MirrorState::default();
    let mut dirty = DirtyState::default();
    let mut files = FileViews::new(limits()).unwrap();
    let project = ProjectId::new();
    let tab = TabId::new();
    let view_key = key(&tab);
    assert_eq!(
        files
            .open_untitled(&mut mirrors, &mut dirty, &project, view_key.clone())
            .unwrap(),
        None
    );
    assert!(!mirrors.untitled_ready(&project));
    let entries = vec![UntitledMirrorEntry {
        tab_id: tab.clone(),
        content: "draft".into(),
        saved_at_ms: 1.0,
    }];
    read_untitled_mirrors(&mut server, &mut mirrors, &project, &entries);
    assert!(mirrors.untitled_ready(&project));
    let view = files
        .open_untitled(&mut mirrors, &mut dirty, &project, view_key.clone())
        .unwrap()
        .expect("untitled view after the mirror list response");
    assert_eq!(files.view(&view_key), Some(view));
    assert_eq!(files.untitled_content(&tab).as_deref(), Some("draft"));
}

#[test]
fn 다시_연결하거나_rescan이_오면_untitled_목록을_다시_읽고_열린_탭은_계속_그린다() {
    let mut server = Server::new();
    let mut mirrors = MirrorState::default();
    let mut dirty = DirtyState::default();
    let mut files = FileViews::new(limits()).unwrap();
    let project = ProjectId::new();
    let tab = TabId::new();
    let view_key = key(&tab);
    files
        .open_untitled(&mut mirrors, &mut dirty, &project, view_key.clone())
        .unwrap();
    read_untitled_mirrors(&mut server, &mut mirrors, &project, &[]);
    let view = files
        .open_untitled(&mut mirrors, &mut dirty, &project, view_key.clone())
        .unwrap()
        .unwrap();
    mirrors.refresh_all();
    assert_eq!(
        files
            .open_untitled(&mut mirrors, &mut dirty, &project, view_key.clone())
            .unwrap(),
        Some(view)
    );
    read_untitled_mirrors(&mut server, &mut mirrors, &project, &[]);
    mirrors.event("fs:rescan-required");
    assert_eq!(mirrors.next_untitled_reads(), vec![project.clone()]);
    mirrors.disconnected();
    mirrors.refresh_all();
    assert_eq!(mirrors.next_untitled_reads(), vec![project]);
}

#[test]
fn untitled_탭의_dirty는_poll의_retain에서_지워지지_않고_layout_set_dirty로_나간다() {
    let mut server = Server::new();
    let mut mirrors = MirrorState::default();
    let mut dirty = DirtyState::default();
    let mut files = FileViews::new(limits()).unwrap();
    let project = ProjectId::new();
    let restored = TabId::new();
    let typed = TabId::new();
    files
        .open_untitled(&mut mirrors, &mut dirty, &project, key(&restored))
        .unwrap();
    let entries = vec![UntitledMirrorEntry {
        tab_id: restored.clone(),
        content: "draft".into(),
        saved_at_ms: 1.0,
    }];
    read_untitled_mirrors(&mut server, &mut mirrors, &project, &entries);
    files
        .open_untitled(&mut mirrors, &mut dirty, &project, key(&restored))
        .unwrap()
        .unwrap();
    files
        .open_untitled(&mut mirrors, &mut dirty, &project, key(&typed))
        .unwrap()
        .unwrap();
    dirty.observe(typed.clone(), true);
    let active = files.bound_tabs();
    dirty.retain(|tab| active.contains(tab));
    let updates = dirty.next_updates();
    assert_eq!(updates.len(), 2);
    for tab in [&restored, &typed] {
        assert!(updates.contains(&DirtyUpdate {
            tab: tab.clone(),
            dirty: true
        }));
    }
    for update in updates {
        let call = update.call();
        assert_eq!(call.command, "layout_set_dirty");
        let tab: TabId = serde_json::from_value(call.args["tabId"].clone()).unwrap();
        let is_dirty: bool = serde_json::from_value(call.args["dirty"].clone()).unwrap();
        assert!(tab == restored || tab == typed);
        assert!(is_dirty);
    }
}

#[test]
fn prune와_convert_명령은_원본_인자를_보낸다() {
    let project = ProjectId::new();
    let tab = TabId::new();
    let prune = prune_mirrors_call(&project, vec!["/root/a.txt".into()]);
    assert_eq!(prune.command, "file_prune_mirrors");
    assert_eq!(
        prune.args,
        json!({"projectId": project, "keepPaths": ["/root/a.txt"]})
    );
    let untitled = prune_untitled_mirrors_call(&project, vec![tab.clone()]);
    assert_eq!(untitled.command, "file_prune_untitled_mirrors");
    assert_eq!(
        untitled.args,
        json!({"projectId": project, "keepTabIds": [tab.clone()]})
    );
    let convert = convert_untitled_call(&tab, "/root/b.txt");
    assert_eq!(convert.command, "layout_convert_untitled");
    assert_eq!(convert.args, json!({"tabId": tab, "path": "/root/b.txt"}));
}

#[test]
fn view_state는_커서와_스크롤을_모나코_모양으로_왕복한다() {
    let mut first = FileViews::new(limits()).unwrap();
    let project = ProjectId::new();
    let tab = TabId::new();
    let view = first
        .bind_untitled(project, key(&tab), tab.clone(), Some("a\nbc"))
        .unwrap();
    first
        .store_mut()
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: vec![
                    Selection { anchor: 2, head: 4 },
                    Selection { anchor: 0, head: 1 },
                ],
            },
            ScrollPosition { x: 3.0, y: 7.0 },
            Vec::new(),
        )
        .unwrap();
    let saved = first.view_state_json(view).expect("persisted view state");
    let parsed: serde_json::Value = serde_json::from_str(&saved).unwrap();
    assert_eq!(parsed["cursorState"][0]["position"]["lineNumber"], 2);
    assert_eq!(parsed["cursorState"][0]["position"]["column"], 3);
    assert_eq!(parsed["viewState"]["scrollLeft"], 3.0);
    assert_eq!(parsed["viewState"]["scrollTopWithoutViewZones"], 7.0);

    let mut second = FileViews::new(limits()).unwrap();
    let other_tab = TabId::new();
    let other = second
        .bind_untitled(
            ProjectId::new(),
            key(&other_tab),
            other_tab.clone(),
            Some("a\nbc"),
        )
        .unwrap();
    second.restore_view_state(other, Some(&saved)).unwrap();
    let state = second.store().views().get(other).unwrap();
    assert_eq!(
        state.selection,
        SelectionSet {
            primary: 0,
            selections: vec![
                Selection { anchor: 2, head: 4 },
                Selection { anchor: 0, head: 1 },
            ],
        }
    );
    assert_eq!(state.scroll, ScrollPosition { x: 3.0, y: 7.0 });
}

#[test]
fn view_state의_column은_한글과_이모지_줄에서_utf16_1_기반으로_왕복한다() {
    const SOURCE: &str = "가😀b\nxy";
    let before_b = SOURCE.find('b').unwrap();
    let after_x = SOURCE.find('y').unwrap();
    let selections = vec![Selection {
        anchor: before_b,
        head: after_x,
    }];
    let mut first = FileViews::new(limits()).unwrap();
    let tab = TabId::new();
    let view = first
        .bind_untitled(ProjectId::new(), key(&tab), tab.clone(), Some(SOURCE))
        .unwrap();
    first
        .store_mut()
        .set_view_state(
            view,
            SelectionSet {
                primary: 0,
                selections: selections.clone(),
            },
            ScrollPosition::default(),
            Vec::new(),
        )
        .unwrap();
    let saved = first.view_state_json(view).expect("persisted view state");
    let parsed: serde_json::Value = serde_json::from_str(&saved).unwrap();
    assert_eq!(
        parsed["cursorState"][0]["selectionStart"],
        json!({"lineNumber": 1, "column": 4})
    );
    assert_eq!(
        parsed["cursorState"][0]["position"],
        json!({"lineNumber": 2, "column": 2})
    );

    let mut second = FileViews::new(limits()).unwrap();
    let other_tab = TabId::new();
    let other = second
        .bind_untitled(
            ProjectId::new(),
            key(&other_tab),
            other_tab.clone(),
            Some(SOURCE),
        )
        .unwrap();
    second.restore_view_state(other, Some(&saved)).unwrap();
    assert_eq!(
        second
            .store()
            .views()
            .get(other)
            .unwrap()
            .selection
            .selections,
        selections
    );
}

#[test]
fn 데스크톱이_쓴_view_state의_접기_선택_스크롤을_읽고_다시_쓰면_데스크톱_출력과_같다() {
    let saved = desktop_view_state();
    let mut views = FileViews::new(limits()).unwrap();
    let view_key = key(&TabId::new());
    let view = load(
        &mut views,
        &view_key,
        opened_file(VIEW_STATE_PATH, FOLD_BODY_TEXT, FileSizeTier::Normal, false),
        OPEN_SEQ,
    );
    views.restore_view_state(view, Some(&saved)).unwrap();
    let document = views.store().views().get(view).unwrap().document;
    let snapshot = views.store().documents().snapshot(document).unwrap();
    let fold = snapshot.rope.line_to_byte(1)..line_content_range(&snapshot, FOLD_BODY_END_LINE).end;
    let state = views.store().views().get(view).unwrap();
    assert_eq!(
        state.selection.selections,
        vec![Selection {
            anchor: 0,
            head: HEADER_END
        }]
    );
    assert_eq!(
        state.scroll,
        ScrollPosition {
            x: PREVIOUS_X,
            y: PREVIOUS_Y
        }
    );
    assert_eq!(state.folds, vec![fold]);
    let written: Value = serde_json::from_str(&views.view_state_json(view).unwrap()).unwrap();
    let desktop: Value = serde_json::from_str(&saved).unwrap();
    assert_eq!(written, desktop);
}

#[test]
fn 모나코의_firstposition_기준_위치는_스크롤_복원으로_넘기고_다시_쓸_때_다른_contribution을_보존한다()
 {
    let mut monaco = native_written()["monacoViewState"].clone();
    monaco["viewState"]["firstPosition"]["lineNumber"] = json!(MONACO_FIRST_LINE);
    monaco["viewState"]["firstPositionDeltaTop"] = json!(MONACO_DELTA_TOP);
    let saved = monaco.to_string();
    let mut views = FileViews::new(limits()).unwrap();
    let view_key = key(&TabId::new());
    let view = load(
        &mut views,
        &view_key,
        opened_file(VIEW_STATE_PATH, FOLD_BODY_TEXT, FileSizeTier::Normal, false),
        OPEN_SEQ,
    );
    views.restore_view_state(view, Some(&saved)).unwrap();
    let document = views.store().views().get(view).unwrap().document;
    let line_start = views
        .store()
        .documents()
        .snapshot(document)
        .unwrap()
        .rope
        .line_to_byte(usize::try_from(MONACO_FIRST_LINE).unwrap() - 1);
    let restore = views
        .store_mut()
        .take_scroll_restore(view)
        .unwrap()
        .expect("monaco firstPosition becomes a scroll restore anchor");
    assert_eq!(restore.byte, Some(line_start));
    assert_eq!(restore.delta_top, MONACO_DELTA_TOP);
    let written: Value = serde_json::from_str(&views.view_state_json(view).unwrap()).unwrap();
    assert_eq!(written["futureField"], json!({"preserve": true}));
    assert_eq!(
        written["contributionsState"]["editor.contrib.futureContribution"],
        json!({"preserve": true})
    );
    assert_eq!(
        written["contributionsState"]["editor.contrib.folding"]["foldedImports"],
        json!(true)
    );
    assert!(written["viewState"].get("firstPosition").is_none());
    assert!(written["viewState"]["scrollTopWithoutViewZones"].is_number());
}

#[test]
fn untitled_탭을_다른_pane으로_옮기면_커서와_스크롤을_새_view로_옮기고_옛_view를_뗀다() {
    let mut files = FileViews::new(limits()).unwrap();
    let project = ProjectId::new();
    let tab = TabId::new();
    let before = key(&tab);
    let old = files
        .bind_untitled(project.clone(), before.clone(), tab.clone(), Some("a\nbc"))
        .unwrap();
    let selection = SelectionSet {
        primary: 0,
        selections: vec![Selection { anchor: 2, head: 4 }],
    };
    let scroll = ScrollPosition { x: 3.0, y: 7.0 };
    files
        .store_mut()
        .set_view_state(old, selection.clone(), scroll.clone(), Vec::new())
        .unwrap();
    let after = moved(&before);
    let new = files
        .bind_untitled(project, after.clone(), tab.clone(), None)
        .unwrap();
    assert!(files.adopt_moved_view(&after).unwrap());
    let state = files.store().views().get(new).unwrap();
    assert_eq!(state.selection, selection);
    assert_eq!(state.scroll, scroll);
    assert_eq!(files.view(&before), None);
    assert_eq!(files.store().views().len(), 1);
    assert_eq!(files.untitled_content(&tab).as_deref(), Some("a\nbc"));
}

#[test]
fn 파일_탭을_다른_pane으로_옮기면_커서와_스크롤을_새_view로_옮기고_옛_view를_뗀다() {
    let mut views = FileViews::new(limits()).unwrap();
    let before = key(&TabId::new());
    let old = load(
        &mut views,
        &before,
        opened_file(PATH, "a\nbc\n", FileSizeTier::Normal, false),
        OPEN_SEQ,
    );
    let selection = SelectionSet {
        primary: 0,
        selections: vec![Selection { anchor: 2, head: 4 }],
    };
    let scroll = ScrollPosition { x: 5.0, y: 9.0 };
    views
        .store_mut()
        .set_view_state(old, selection.clone(), scroll.clone(), Vec::new())
        .unwrap();
    let saved = views.view_state_json(old).unwrap();
    let after = moved(&before);
    let new = views
        .bind(after.clone(), PATH)
        .unwrap()
        .expect("the loaded document attaches the moved view at once");
    assert!(views.adopt_moved_view(&after).unwrap());
    let state = views.store().views().get(new).unwrap();
    assert_eq!(state.selection, selection);
    assert_eq!(state.scroll, scroll);
    assert_eq!(views.view(&before), None);
    assert_eq!(views.bound_path(&before), None);
    assert_eq!(views.store().views().len(), 1);
    assert_eq!(views.view_state_json(new).unwrap(), saved);
}

#[test]
fn 닫힌_탭의_파일과_untitled_바인딩을_찾아_문서를_놓는다() {
    let mut views = FileViews::new(limits()).unwrap();
    let live = TabId::new();
    let closed = TabId::new();
    let untitled = TabId::new();
    let live_key = key(&live);
    let closed_key = key(&closed);
    let untitled_key = key(&untitled);
    load(
        &mut views,
        &live_key,
        opened_file(PATH, "a", FileSizeTier::Normal, false),
        OPEN_SEQ,
    );
    let closed_view = load(
        &mut views,
        &closed_key,
        opened_file(OTHER_PATH, "b", FileSizeTier::Normal, false),
        OPEN_SEQ + 1,
    );
    type_text(views.store_mut(), closed_view, " discarded").unwrap();
    views
        .bind_untitled(
            ProjectId::new(),
            untitled_key.clone(),
            untitled.clone(),
            None,
        )
        .unwrap();
    for layout_key in [&live_key, &closed_key, &untitled_key] {
        views.mark_layout_tab(layout_key.clone());
    }
    assert_eq!(views.store().documents().len(), 3);
    let mut stale = views.stale_keys(|tab| tab == &live);
    stale.sort_by(|left, right| left.tab.to_string().cmp(&right.tab.to_string()));
    let mut expected = vec![closed_key.clone(), untitled_key.clone()];
    expected.sort_by(|left, right| left.tab.to_string().cmp(&right.tab.to_string()));
    assert_eq!(stale, expected);
    views.discard_closed(&closed_key).unwrap();
    assert!(
        MirrorWrites::default()
            .release_closed_untitled(&mut views, &untitled_key, Duration::ZERO)
            .unwrap()
    );
    assert_eq!(views.store().documents().len(), 1);
    assert_eq!(views.store().views().len(), 1);
    assert!(views.stale_keys(|tab| tab == &live).is_empty());
    assert_eq!(views.bind(closed_key, OTHER_PATH).unwrap(), None);
    assert!(matches!(views.state(OTHER_PATH), FileState::Loading));
    assert_eq!(views.next_reads(), vec![OTHER_PATH.to_owned()]);
}

#[test]
fn 레이아웃_탭으로_묶지_않은_바인딩과_옮겨_떼어낸_view는_닫힌_탭_정리에서_빠진다() {
    let mut views = FileViews::new(limits()).unwrap();
    let direct_key = key(&TabId::new());
    let layout_key = key(&TabId::new());
    load(
        &mut views,
        &direct_key,
        opened_file(PATH, "a", FileSizeTier::Normal, false),
        OPEN_SEQ,
    );
    load(
        &mut views,
        &layout_key,
        opened_file(OTHER_PATH, "b", FileSizeTier::Normal, false),
        OPEN_SEQ + 1,
    );
    views.mark_layout_tab(layout_key.clone());
    let moved_key = moved(&layout_key);
    views.bind(moved_key.clone(), OTHER_PATH).unwrap();
    views.mark_layout_tab(moved_key.clone());
    assert!(views.adopt_moved_view(&moved_key).unwrap());
    assert_eq!(views.bound_path(&layout_key), None);
    assert_eq!(views.stale_keys(|_| false), vec![moved_key.clone()]);
    assert!(views.stale_keys(|tab| tab == &moved_key.tab).is_empty());
    views.unbind(&moved_key).unwrap();
    assert!(views.stale_keys(|_| false).is_empty());
    assert_eq!(views.bound_path(&direct_key), Some(PATH));
}

#[test]
fn 닫힌_untitled_탭은_응답_전_반복_poll에서_자기_미러_쓰기를_한_번만_보내고_응답_뒤_문서를_놓는다()
{
    const POLL_INTERVAL: Duration = Duration::from_millis(16);
    const POLLS_BEFORE_RESPONSE: u32 = 8;
    let mut server = Server::new();
    let mut writes = MirrorWrites::default();
    let mut files = FileViews::new(limits()).unwrap();
    let project = ProjectId::new();
    let closed = TabId::new();
    let open = TabId::new();
    let closed_key = key(&closed);
    let open_key = key(&open);
    let mut revisions = Vec::new();
    for (tab_key, text) in [(&closed_key, "closing draft"), (&open_key, "open draft")] {
        let tab = &tab_key.tab;
        let view = files
            .bind_untitled(project.clone(), tab_key.clone(), tab.clone(), None)
            .unwrap();
        files.mark_layout_tab(tab_key.clone());
        type_text(files.store_mut(), view, text).unwrap();
        let document = files.untitled_document(tab).unwrap();
        let revision = files
            .store()
            .documents()
            .snapshot(document)
            .unwrap()
            .revision;
        writes.observe_untitled(
            project.clone(),
            tab.clone(),
            document,
            revision,
            Duration::ZERO,
        );
        revisions.push(revision);
    }
    let closed_revision = revisions[0];
    let documents_before = files.store().documents().len();
    let mut sent = Vec::new();
    let mut now = Duration::ZERO;
    for _ in 0..POLLS_BEFORE_RESPONSE {
        now += POLL_INTERVAL;
        assert!(now < UNTITLED_MIRROR_DEBOUNCE);
        assert_eq!(
            files.stale_keys(|tab| tab == &open),
            vec![closed_key.clone()]
        );
        assert!(
            !writes
                .release_closed_untitled(&mut files, &closed_key, now)
                .unwrap()
        );
        for request in writes.prepare_ready_untitled(&files, now) {
            let seq = server.send(&request.call());
            writes.untitled_sent(request.project(), request.tab(), request.revision());
            sent.push((seq, request));
        }
    }
    let [(seq, request)] = sent.as_slice() else {
        panic!(
            "one write for the closed tab before its response, got {:?}",
            sent.iter()
                .map(|(_, request)| (request.tab().clone(), request.revision()))
                .collect::<Vec<_>>()
        )
    };
    assert_eq!(
        (request.tab(), request.revision()),
        (&closed, closed_revision)
    );
    let sent_tab: TabId = serde_json::from_value(request.call().args["tabId"].clone()).unwrap();
    let content: String = serde_json::from_value(request.call().args["content"].clone()).unwrap();
    assert_eq!(
        (sent_tab, content.as_str()),
        (closed.clone(), "closing draft")
    );
    assert_eq!(files.store().documents().len(), documents_before);
    let result = server.respond(*seq, serde_json::to_value(()).unwrap());
    assert!(result.is_ok());
    writes.untitled_committed(&project, &closed, closed_revision, now);
    now += POLL_INTERVAL;
    assert!(
        writes
            .release_closed_untitled(&mut files, &closed_key, now)
            .unwrap()
    );
    assert_eq!(files.untitled_document(&closed), None);
    assert_eq!(files.store().documents().len(), documents_before - 1);
    assert!(files.stale_keys(|tab| tab == &open).is_empty());
    assert!(writes.prepare_ready_untitled(&files, now).is_empty());
    let open_writes = writes.prepare_ready_untitled(&files, UNTITLED_MIRROR_DEBOUNCE);
    let [open_write] = open_writes.as_slice() else {
        panic!("the open tab keeps its debounce, got {}", open_writes.len())
    };
    assert_eq!(
        (open_write.tab(), open_write.revision()),
        (&open, revisions[1])
    );
}

#[test]
fn cmd_s는_서버_dto로_읽히는_file_save를_준비하고_응답으로_dirty를_푼다() {
    let mut server = Server::new();
    let mut views = FileViews::new(limits()).unwrap();
    let view_key = key(&TabId::new());
    let view = load(
        &mut views,
        &view_key,
        opened_file(PATH, "a\n", FileSizeTier::Normal, false),
        OPEN_SEQ,
    );
    let context = egui::Context::default();
    let presentation = EditorPresentation::default();
    let flags = CleanupFlags {
        trim_trailing_whitespace: false,
        insert_final_newline: false,
    };
    let mut ignore = |_: FoldControl| {};
    frame(
        &context,
        &mut views,
        &view_key,
        &presentation,
        Some(flags),
        &mut ignore,
        Vec::new(),
    );
    let typed = frame(
        &context,
        &mut views,
        &view_key,
        &presentation,
        Some(flags),
        &mut ignore,
        vec![Event::Text("x".into())],
    );
    assert!(typed.editor.unwrap().changed);
    assert!(typed.save.is_none());
    let document = views.store().views().get(view).unwrap().document;
    let content = views
        .store()
        .documents()
        .snapshot(document)
        .unwrap()
        .rope
        .to_string();
    let saved = frame(
        &context,
        &mut views,
        &view_key,
        &presentation,
        Some(flags),
        &mut ignore,
        vec![Event::Key {
            key: Key::S,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        }],
    );
    let request = saved
        .save
        .expect("cmd+s prepares a save")
        .expect("a dirty writable file saves");
    let call = request.call();
    assert_eq!(call.command, "file_save");
    let path: String = serde_json::from_value(call.args["path"].clone()).unwrap();
    let written: String = serde_json::from_value(call.args["content"].clone()).unwrap();
    assert_eq!(path, PATH);
    assert_eq!(written, content);
    let seq = server.send(&call);
    views.save_sent(request, seq);
    let result = server.respond(seq, Value::Null);
    assert!(views.response(seq, &result));
    assert!(!views.store().documents().snapshot(document).unwrap().dirty);
    assert!(views.take_events().iter().any(|event| matches!(
        event,
        FileEvent::SaveFinished { result: Ok(false), path, .. } if path == PATH
    )));
}

#[test]
fn 읽기_전용_파일의_cmd_s는_저장하지_않고_읽기_전용_오류를_돌려준다() {
    let mut views = FileViews::new(limits()).unwrap();
    let view_key = key(&TabId::new());
    load(
        &mut views,
        &view_key,
        opened_file(PATH, "a\n", FileSizeTier::Normal, true),
        OPEN_SEQ,
    );
    let context = egui::Context::default();
    let mut ignore = |_: FoldControl| {};
    let flags = CleanupFlags {
        trim_trailing_whitespace: false,
        insert_final_newline: false,
    };
    let presentation = EditorPresentation::default();
    frame(
        &context,
        &mut views,
        &view_key,
        &presentation,
        Some(flags),
        &mut ignore,
        Vec::new(),
    );
    let saved = frame(
        &context,
        &mut views,
        &view_key,
        &presentation,
        Some(flags),
        &mut ignore,
        vec![Event::Key {
            key: Key::S,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: Modifiers::COMMAND,
        }],
    );
    assert!(matches!(saved.save, Some(Err(EditorError::ReadOnly))));
}

#[test]
fn 원격_파일_탭은_보통_크기_문서에서_접기를_켜고_접힌_줄의_chevron을_그린다() {
    const SOURCE: &str = "a\n  b\n  c\nd\n";
    for (tier, is_foldable) in [(FileSizeTier::Normal, true), (FileSizeTier::Large, false)] {
        let mut views = FileViews::new(limits()).unwrap();
        let view_key = key(&TabId::new());
        let view = load(
            &mut views,
            &view_key,
            opened_file(PATH, SOURCE, tier, false),
            OPEN_SEQ,
        );
        let document = views.store().views().get(view).unwrap().document;
        let snapshot = views.store().documents().snapshot(document).unwrap();
        let fold = snapshot.rope.line_to_byte(1)..line_content_range(&snapshot, 2).end;
        views
            .store_mut()
            .set_view_state(
                view,
                SelectionSet::default(),
                ScrollPosition::default(),
                vec![fold.clone()],
            )
            .unwrap();
        let mut presentation = EditorPresentation::default();
        taide_native_ui::presentation::apply_document_tier(&mut presentation, tier);
        assert_eq!(presentation.options.folding, is_foldable);
        let painted = Cell::new(0);
        let mut paint = |_: FoldControl| painted.set(painted.get() + 1);
        frame(
            &egui::Context::default(),
            &mut views,
            &view_key,
            &presentation,
            None,
            &mut paint,
            Vec::new(),
        );
        let folds = views.store().views().get(view).unwrap().folds.clone();
        if is_foldable {
            assert_eq!(folds, vec![fold], "{tier:?}");
            assert!(painted.get() > 0, "{tier:?}");
        } else {
            assert!(folds.is_empty(), "{tier:?}");
            assert_eq!(painted.get(), 0, "{tier:?}");
        }
    }
}

#[test]
fn new_untitled_intent는_layout_open_untitled를_보낸다() {
    let project = ProjectId::new();
    let pane = PaneId::new();
    let call = taide_remote_web::remote_editor::new_untitled_call(&project, &pane);
    assert_eq!(call.command, "layout_open_untitled");
    assert_eq!(call.args, json!({"projectId": project, "target": pane}));
}

#[test]
fn mirror_retain은_활성_프로젝트의_untitled_항목만_남긴다() {
    let mut mirrors = MirrorState::default();
    let active = ProjectId::new();
    let inactive = ProjectId::new();
    mirrors.request_untitled(active.clone());
    mirrors.request_untitled(inactive.clone());
    mirrors.retain(|project| project == &active);
    assert_eq!(mirrors.next_untitled_reads(), vec![active]);
    assert!(mirrors.next_untitled_reads().iter().all(|p| p != &inactive));
}

#[test]
fn flush_status는_untitled_대기를_포함한다() {
    let mut writes = MirrorWrites::default();
    let project = ProjectId::new();
    let tab = TabId::new();
    let mut files = FileViews::new(limits()).unwrap();
    files
        .bind_untitled(project.clone(), key(&tab), tab.clone(), Some("draft"))
        .unwrap();
    let document = files.untitled_document(&tab).unwrap();
    writes.observe_untitled(project.clone(), tab.clone(), document, 1, Duration::ZERO);
    assert_eq!(writes.flush_status(), MirrorFlushStatus::Pending);
    writes
        .prepare_untitled(&project, &tab, "draft".into())
        .expect("request");
    writes.untitled_committed(&project, &tab, 1, Duration::ZERO);
    assert_eq!(writes.flush_status(), MirrorFlushStatus::Ready);
}

#[test]
fn untitled_쓰기_디바운스는_마지막_편집의_내용을_한_번만_준비한다() {
    const SECOND_EDIT: Duration = Duration::from_millis(100);
    let mut writes = MirrorWrites::default();
    let project = ProjectId::new();
    let tab = TabId::new();
    let mut files = FileViews::new(limits()).unwrap();
    let view = files
        .bind_untitled(project.clone(), key(&tab), tab.clone(), None)
        .unwrap();
    let document = files.untitled_document(&tab).unwrap();
    type_text(files.store_mut(), view, "first").unwrap();
    let first = files
        .store()
        .documents()
        .snapshot(document)
        .unwrap()
        .revision;
    writes.observe_untitled(
        project.clone(),
        tab.clone(),
        document,
        first,
        Duration::ZERO,
    );
    type_text(files.store_mut(), view, " last").unwrap();
    let last = files
        .store()
        .documents()
        .snapshot(document)
        .unwrap()
        .revision;
    assert_ne!(first, last);
    writes.observe_untitled(project.clone(), tab.clone(), document, last, SECOND_EDIT);
    assert!(
        writes
            .prepare_ready_untitled(&files, UNTITLED_MIRROR_DEBOUNCE)
            .is_empty()
    );
    let requests = writes.prepare_ready_untitled(&files, SECOND_EDIT + UNTITLED_MIRROR_DEBOUNCE);
    let [request] = requests.as_slice() else {
        panic!("one debounced write, got {}", requests.len())
    };
    assert_eq!(request.revision(), last);
    let call = request.call();
    assert_eq!(call.command, "file_mirror_untitled");
    let sent_project: ProjectId = serde_json::from_value(call.args["projectId"].clone()).unwrap();
    let sent_tab: TabId = serde_json::from_value(call.args["tabId"].clone()).unwrap();
    let content: String = serde_json::from_value(call.args["content"].clone()).unwrap();
    assert_eq!((sent_project, sent_tab), (project, tab));
    assert_eq!(content, "first last");
    assert!(
        writes
            .prepare_ready_untitled(&files, SECOND_EDIT + UNTITLED_MIRROR_DEBOUNCE)
            .is_empty()
    );
}

#[test]
fn untitled를_undo로_비워도_requires_save가_남아_빈_내용을_미러에_쓴다() {
    let mut writes = MirrorWrites::default();
    let project = ProjectId::new();
    let tab = TabId::new();
    let mut files = FileViews::new(limits()).unwrap();
    let view = files
        .bind_untitled(project.clone(), key(&tab), tab.clone(), None)
        .unwrap();
    let document = files.untitled_document(&tab).unwrap();
    type_text(files.store_mut(), view, "secret").unwrap();
    let typed = files
        .store()
        .documents()
        .snapshot(document)
        .unwrap()
        .revision;
    writes.observe_untitled(
        project.clone(),
        tab.clone(),
        document,
        typed,
        Duration::ZERO,
    );
    let first = writes.prepare_ready_untitled(&files, UNTITLED_MIRROR_DEBOUNCE);
    assert_eq!(first.len(), 1);
    writes.untitled_committed(&project, &tab, typed, UNTITLED_MIRROR_DEBOUNCE);
    assert!(files.store_mut().undo(document).unwrap());
    let undone = files.store().documents().snapshot(document).unwrap();
    assert!(undone.dirty);
    assert_eq!(undone.rope.to_string(), "");
    writes.observe_untitled(
        project.clone(),
        tab.clone(),
        document,
        undone.revision,
        UNTITLED_MIRROR_DEBOUNCE,
    );
    let second = writes.prepare_ready_untitled(&files, UNTITLED_MIRROR_DEBOUNCE * 2);
    let [request] = second.as_slice() else {
        panic!("the cleared draft is written too, got {}", second.len())
    };
    let content: String = serde_json::from_value(request.call().args["content"].clone()).unwrap();
    assert_eq!(content, "");
}

#[test]
fn 재시도는_연결_종료로_실패한_untitled_미러_쓰기를_다시_준비한다() {
    let mut writes = MirrorWrites::default();
    let project = ProjectId::new();
    let tab = TabId::new();
    let mut files = FileViews::new(limits()).unwrap();
    let view = files
        .bind_untitled(project.clone(), key(&tab), tab.clone(), None)
        .unwrap();
    let document = files.untitled_document(&tab).unwrap();
    type_text(files.store_mut(), view, "draft").unwrap();
    let revision = files
        .store()
        .documents()
        .snapshot(document)
        .unwrap()
        .revision;
    writes.observe_untitled(
        project.clone(),
        tab.clone(),
        document,
        revision,
        Duration::ZERO,
    );
    writes.disconnected();
    assert!(matches!(
        writes.flush_status(),
        MirrorFlushStatus::Failed(_)
    ));
    writes.retry(UNTITLED_MIRROR_DEBOUNCE);
    assert_eq!(writes.flush_status(), MirrorFlushStatus::Pending);
    let requests = writes.prepare_ready_untitled(&files, UNTITLED_MIRROR_DEBOUNCE);
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].revision(), revision);
}
