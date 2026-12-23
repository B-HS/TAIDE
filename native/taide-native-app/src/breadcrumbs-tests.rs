use super::*;
use taide_model::{
    file::{FileSizeTier, OpenedFile},
    layout::{AuxWindowLayout, PaneNode, Tab},
    paths::AppPaths,
};
use taide_native_editor::{
    document_symbols::{Symbol, SymbolKind},
    store::{EditorLimits, EditorStore},
};

const PATH: &str = "/project/src/current.rs";
const ROOT: &str = "/project";
const GENERATION: u64 = 41;
const MAX_BYTES: usize = 4096;
const CONTENT_BYTES: usize = 128;
const SCREEN: egui::Vec2 = vec2(800.0, 350.0);
const EXTERNAL_ID: &str = "breadcrumb-external";
const BAR_ID: &str = "breadcrumb-test";
const TIME_STEP: f64 = 0.05;
const TYPEAHEAD_DELAY: f64 = 1.1;

fn document() -> (EditorStore, DocumentSnapshot, Source) {
    let mut store = EditorStore::new(EditorLimits {
        max_documents: 2,
        max_views: 2,
        max_undo_groups: 2,
        max_document_bytes: MAX_BYTES,
    })
    .unwrap();
    let document = store
        .open_file(
            PATH.into(),
            OpenedFile {
                path: PATH.into(),
                content: "x".repeat(CONTENT_BYTES),
                byte_size: CONTENT_BYTES.try_into().unwrap(),
                line_count: 1,
                language_id: "rust".into(),
                tier: FileSizeTier::Normal,
                read_only: true,
                encoding_lossy: false,
                modified_ms: 0.0,
                editor_config: Default::default(),
            },
        )
        .unwrap();
    let snapshot = store.documents().snapshot(document).unwrap();
    let source = Source {
        project: ProjectId::new(),
        pane: PaneId::new(),
        tab: TabId::new(),
        path: PATH.into(),
        document,
        revision: snapshot.revision,
        language: "rust".into(),
        generation: GENERATION,
    };
    (store, snapshot, source)
}

fn layout(source: &Source) -> ProjectLayout {
    let mut layout = taide_layout::service::default_layout();
    layout.focused_pane = source.pane.clone();
    layout.root = PaneNode::Leaf {
        id: source.pane.clone(),
        tabs: vec![Tab {
            id: source.tab.clone(),
            kind: TabKind::File {
                path: source.path.clone(),
            },
            title: "current.rs".into(),
            pinned: false,
            preview: false,
            dirty: false,
            view_state: None,
        }],
        active: Some(source.tab.clone()),
    };
    layout
}

fn symbols() -> Vec<Symbol> {
    [
        ("Outer", None, 0..90),
        ("first", Some(0), 10..35),
        ("second", Some(0), 40..75),
        ("only", Some(1), 20..25),
        ("Next", None, 100..120),
    ]
    .into_iter()
    .map(|(name, parent, bytes)| Symbol {
        name: name.into(),
        detail: String::new(),
        kind: SymbolKind::FUNCTION,
        tags: Vec::new(),
        parent,
        container_label: String::new(),
        selection: bytes.clone(),
        bytes,
    })
    .collect()
}

fn rows() -> Vec<TreeRow> {
    [
        ("src", "/project/src", TreeEntryKind::Directory),
        ("other.rs", "/project/src/other.rs", TreeEntryKind::File),
        ("current.rs", PATH, TreeEntryKind::File),
        ("nested", "/project/src/nested", TreeEntryKind::Directory),
        (
            "child.rs",
            "/project/src/nested/child.rs",
            TreeEntryKind::File,
        ),
    ]
    .into_iter()
    .map(|(name, path, kind)| TreeRow {
        name: name.into(),
        path: path.into(),
        kind,
        depth: 0,
        expanded: false,
        has_children: false,
    })
    .collect()
}

fn key(key: egui::Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

struct Harness {
    ctx: egui::Context,
    locale: ResolvedLocale,
    appearance: Appearance,
    icons: Icons,
    external: String,
    time: f64,
}

impl Harness {
    fn new() -> Self {
        let state = taide_runtime::AppState::new(AppPaths::new(
            std::env::temp_dir().join(format!("taide-breadcrumb-theme-{}", ProjectId::new())),
        ));
        let theme =
            taide_runtime::theme_actions::theme_get(&state, "vscode-dark-modern".into()).unwrap();
        let ctx = egui::Context::default();
        ctx.enable_accesskit();
        Self {
            ctx,
            locale: ResolvedLocale {
                id: "en".into(),
                name: "English".into(),
                warnings: Vec::new(),
                messages: serde_json::from_str(include_str!(
                    "../../../crates/taide-locale/resources/locales/en.json"
                ))
                .unwrap(),
            },
            appearance: Appearance::new(&theme).unwrap(),
            icons: Icons::new().unwrap(),
            external: String::new(),
            time: 0.0,
        }
    }

    fn frame(
        &mut self,
        bar: &mut Bar,
        scope: Scope<'_>,
        events: Vec<egui::Event>,
    ) -> (Output, egui::FullOutput) {
        self.time += TIME_STEP;
        let mut shown = None;
        let mut output = self.ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                events,
                time: Some(self.time),
                ..Default::default()
            },
            |ui| {
                ui.add(egui::TextEdit::singleline(&mut self.external).id(Id::new(EXTERNAL_ID)));
                shown = Some(
                    bar.show(
                        ui,
                        Id::new(BAR_ID),
                        Scope {
                            source: scope.source.clone(),
                            root: scope.root,
                            caret: scope.caret,
                            symbols: scope.symbols,
                            rows: scope.rows,
                        },
                        &self.locale,
                        &self.appearance,
                        &mut self.icons,
                    )
                    .unwrap(),
                );
                let _response = ui.button("editor placeholder");
            },
        );
        output.textures_delta.clear();
        (shown.unwrap(), output)
    }
}

fn scope<'a>(
    source: &Source,
    symbols: &'a [Symbol],
    rows: &'a [TreeRow],
    caret: usize,
) -> Scope<'a> {
    Scope {
        source: Some(source.clone()),
        root: ROOT,
        caret: Some(caret),
        symbols: SymbolIndex {
            document: None,
            entries: Some(symbols),
            generation: source.generation,
            is_pending: false,
        },
        rows,
    }
}

#[test]
fn breadcrumb_원본은_문서_버전_언어_세대와_주창_보조창의_활성_탭을_검증한다() {
    const AUX_SLOT: u32 = 3;
    let (_, snapshot, source) = document();
    assert!(source.describes(&snapshot, GENERATION));
    assert!(!source.describes(&snapshot, GENERATION + 1));
    let mut changed = snapshot.clone();
    changed.revision += 1;
    assert!(!source.describes(&changed, GENERATION));
    changed = snapshot.clone();
    changed.metadata.language_id = "typescript".into();
    assert!(!source.describes(&changed, GENERATION));
    let mut layout = layout(&source);
    assert!(source.is_active(&layout));
    let PaneNode::Leaf { active, .. } = &mut layout.root else {
        panic!("leaf")
    };
    *active = None;
    assert!(!source.is_active(&layout));
    let root = crate::breadcrumbs::tests::layout(&source).root;
    layout.auxiliary_windows.push(AuxWindowLayout {
        slot: AUX_SLOT,
        root,
        focused_pane: source.pane.clone(),
    });
    assert!(source.is_active(&layout));
    layout.auxiliary_windows.clear();
    assert!(!source.is_active(&layout));
}

#[test]
fn 경로와_현재_caret_심볼은_한줄_32px_막대와_실제_수준_형제_메뉴를_사용한다() {
    let (_, _, source) = document();
    let symbols = symbols();
    let rows = rows();
    let mut h = Harness::new();
    let mut bar = Bar::default();
    let (initial, _) = h.frame(&mut bar, scope(&source, &symbols, &rows, 22), Vec::new());
    assert_eq!(initial.segments.len(), 5);
    assert!(
        initial
            .segments
            .iter()
            .all(|response| response.rect.height() < HEIGHT)
    );
    assert!(!initial.segments[4].sense.is_focusable());
    let trigger = initial.segments[3].id;
    h.ctx.memory_mut(|memory| memory.request_focus(trigger));
    h.frame(&mut bar, scope(&source, &symbols, &rows, 22), Vec::new());
    let (opened, _) = h.frame(
        &mut bar,
        scope(&source, &symbols, &rows, 22),
        vec![key(egui::Key::Enter)],
    );
    assert_eq!(opened.entries.len(), 2);
    assert!(opened.actions.is_empty());
    let (visible, _) = h.frame(&mut bar, scope(&source, &symbols, &rows, 22), Vec::new());
    assert!(visible.entries.iter().all(Response::enabled));
    assert_eq!(
        h.ctx.memory(|memory| memory.focused()),
        Some(visible.entries[0].id)
    );
    let (moved, _) = h.frame(
        &mut bar,
        scope(&source, &symbols, &rows, 22),
        vec![key(egui::Key::ArrowDown)],
    );
    assert_eq!(
        h.ctx.memory(|memory| memory.focused()),
        Some(opened.entries[1].id),
        "popup={} rows={:?} action-indices={:?}",
        Popup::is_any_open(&h.ctx),
        moved
            .entries
            .iter()
            .map(|row| (row.id, row.rect, row.clicked(), row.has_focus()))
            .collect::<Vec<_>>(),
        moved
            .actions
            .iter()
            .filter_map(|action| match action {
                Action::RevealSymbol { index, .. } => Some(*index),
                _ => None,
            })
            .collect::<Vec<_>>()
    );
    let (selected, _) = h.frame(
        &mut bar,
        scope(&source, &symbols, &rows, 22),
        vec![key(egui::Key::Enter)],
    );
    assert!(
        matches!(selected.actions.as_slice(), [Action::RevealSymbol { source: selected_source, index: 2 }] if selected_source == &source)
    );
    assert!(!Popup::is_any_open(&h.ctx));
}

#[test]
fn 경로_메뉴는_tree를_준비하고_직계_파일만_열며_directory와_외부입력_ime를_보존한다() {
    let (_, _, source) = document();
    let symbols = symbols();
    let rows = rows();
    let mut h = Harness::new();
    let mut bar = Bar::default();
    let (initial, _) = h.frame(&mut bar, scope(&source, &symbols, &rows, 22), Vec::new());
    h.ctx
        .memory_mut(|memory| memory.request_focus(initial.segments[1].id));
    h.frame(&mut bar, scope(&source, &symbols, &rows, 22), Vec::new());
    let (opened, _) = h.frame(
        &mut bar,
        scope(&source, &symbols, &rows, 22),
        vec![key(egui::Key::Enter)],
    );
    assert!(
        matches!(opened.actions.as_slice(), [Action::RevealTree(selected)] if selected == &source)
    );
    assert_eq!(opened.entries.len(), 3);
    assert!(!opened.entries[2].sense.is_focusable());
    h.frame(&mut bar, scope(&source, &symbols, &rows, 22), Vec::new());
    let focused = h.ctx.memory(|memory| memory.focused());
    h.frame(
        &mut bar,
        scope(&source, &symbols, &rows, 22),
        vec![egui::Event::Ime(egui::ImeEvent::Preedit {
            text: "조합".into(),
            active_range_chars: None,
        })],
    );
    h.frame(
        &mut bar,
        scope(&source, &symbols, &rows, 22),
        vec![key(egui::Key::ArrowDown)],
    );
    assert_eq!(h.ctx.memory(|memory| memory.focused()), focused);
    let (commit, _) = h.frame(
        &mut bar,
        scope(&source, &symbols, &rows, 22),
        vec![
            egui::Event::Ime(egui::ImeEvent::Commit("완료".into())),
            key(egui::Key::Enter),
        ],
    );
    assert!(commit.actions.is_empty());
    h.ctx
        .memory_mut(|memory| memory.request_focus(Id::new(EXTERNAL_ID)));
    let (external, _) = h.frame(
        &mut bar,
        scope(&source, &symbols, &rows, 22),
        vec![egui::Event::Text("external".into()), key(egui::Key::Enter)],
    );
    assert!(external.actions.is_empty());
    assert_eq!(h.external, "external");
    h.ctx
        .memory_mut(|memory| memory.request_focus(opened.entries[0].id));
    h.frame(&mut bar, scope(&source, &symbols, &rows, 22), Vec::new());
    let (selected, _) = h.frame(
        &mut bar,
        scope(&source, &symbols, &rows, 22),
        vec![key(egui::Key::Enter)],
    );
    assert!(
        matches!(selected.actions.as_slice(), [Action::OpenFile { source: selected_source, path }] if selected_source == &source && path == "/project/src/other.rs")
    );
}

#[test]
fn 열린_메뉴의_앞이나_뒤_단추를_눌러_다른_메뉴를_열면_앞서_연_메뉴는_닫는_전환으로_사라진다() {
    const PATH_TRIGGER: usize = 1;
    const SYMBOL_TRIGGER: usize = 3;
    const SETTLE_FRAMES: usize = 8;
    const PATH_ENTRY: &str = "other.rs";
    const SYMBOL_ENTRY: &str = "second";
    let (_, _, source) = document();
    let symbols = symbols();
    let rows = rows();
    let shows = |output: &egui::FullOutput, text: &str| {
        output.shapes.iter().any(|clipped| {
            matches!(&clipped.shape, egui::Shape::Text(shape) if shape.galley.text() == text)
        })
    };
    let click = |position: egui::Pos2| {
        let button = |pressed| egui::Event::PointerButton {
            pos: position,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        vec![
            egui::Event::PointerMoved(position),
            button(true),
            button(false),
        ]
    };
    for (opened, next) in [
        ((SYMBOL_TRIGGER, SYMBOL_ENTRY), (PATH_TRIGGER, PATH_ENTRY)),
        ((PATH_TRIGGER, PATH_ENTRY), (SYMBOL_TRIGGER, SYMBOL_ENTRY)),
    ] {
        let mut h = Harness::new();
        let mut bar = Bar::default();
        let (initial, _) = h.frame(&mut bar, scope(&source, &symbols, &rows, CARET), Vec::new());
        let press = |trigger: usize| click(initial.segments[trigger].rect.center());
        h.frame(
            &mut bar,
            scope(&source, &symbols, &rows, CARET),
            press(opened.0),
        );
        let mut output = egui::FullOutput::default();
        for _ in 0..SETTLE_FRAMES {
            (_, output) = h.frame(&mut bar, scope(&source, &symbols, &rows, CARET), Vec::new());
        }
        assert!(shows(&output, opened.1) && !shows(&output, next.1));

        h.frame(
            &mut bar,
            scope(&source, &symbols, &rows, CARET),
            press(next.0),
        );
        let (_, closing) = h.frame(&mut bar, scope(&source, &symbols, &rows, CARET), Vec::new());
        assert!(
            shows(&closing, opened.1),
            "{} vanished without its close transition",
            opened.1
        );
        for _ in 0..SETTLE_FRAMES {
            (_, output) = h.frame(&mut bar, scope(&source, &symbols, &rows, CARET), Vec::new());
        }
        assert!(shows(&output, next.1) && !shows(&output, opened.1));
    }
}

#[test]
fn 열린_메뉴는_편집_세대_커서_체인_탭과_프로젝트_만료에서_닫힌다() {
    let (_, _, source) = document();
    let symbols = symbols();
    let rows = rows();
    let mut h = Harness::new();
    let mut views = Views::default();
    let mut current = source.clone();
    for change in 0..3 {
        let bar = views.entry(egui::ViewportId::ROOT, &current);
        let (initial, _) = h.frame(bar, scope(&current, &symbols, &rows, 22), Vec::new());
        h.ctx
            .memory_mut(|memory| memory.request_focus(initial.segments[3].id));
        h.frame(bar, scope(&current, &symbols, &rows, 22), Vec::new());
        h.frame(
            bar,
            scope(&current, &symbols, &rows, 22),
            vec![key(egui::Key::Enter)],
        );
        assert!(Popup::is_any_open(&h.ctx));
        if change == 0 {
            current.revision += 1;
        }
        if change == 1 {
            current.generation += 1;
        }
        h.frame(
            bar,
            scope(
                &current,
                &symbols,
                &rows,
                if change == 2 { 110 } else { 22 },
            ),
            Vec::new(),
        );
        assert!(!Popup::is_any_open(&h.ctx));
    }
    let live = HashMap::from([(source.project.clone(), layout(&source))]);
    let tree = ShellSlotTree::Leaf {
        slot_id: taide_model::ids::ShellSlotId::new(),
        project_id: source.project.clone(),
    };
    views.reconcile(
        &h.ctx,
        &live,
        Some(&tree),
        &taide_native_ui::shell::WindowScope::Main,
    );
    assert_eq!(views.entries.len(), 1);
    views.reconcile(
        &h.ctx,
        &live,
        None,
        &taide_native_ui::shell::WindowScope::Main,
    );
    assert!(views.entries.is_empty());
    views.reconcile(
        &h.ctx,
        &HashMap::new(),
        None,
        &taide_native_ui::shell::WindowScope::Main,
    );
    assert!(views.entries.is_empty());
    let mut bar = Bar::default();
    let (empty, paint) = h.frame(
        &mut bar,
        Scope {
            source: None,
            root: ROOT,
            caret: None,
            symbols: SymbolIndex::default(),
            rows: &rows,
        },
        Vec::new(),
    );
    assert!(empty.segments.is_empty());
    assert!(paint.shapes.iter().any(|shape| matches!(&shape.shape, egui::epaint::Shape::Text(text) if text.galley.job.text == "No active file")));
}

#[test]
fn breadcrumb_5000개_형제_메뉴는_표시영역만_그리고_end_선택과_세대_교체를_보존한다() {
    const SYMBOL_COUNT: usize = 5000;
    const MAX_PAINTED_ROWS: usize = 50;
    let (_, _, source) = document();
    let symbols = (0..SYMBOL_COUNT)
        .map(|index| Symbol {
            name: format!("Name{index}"),
            detail: String::new(),
            kind: SymbolKind::FUNCTION,
            tags: Vec::new(),
            parent: None,
            container_label: String::new(),
            selection: 0..1,
            bytes: 0..1,
        })
        .collect::<Vec<_>>();
    let mut h = Harness::new();
    let mut bar = Bar::default();
    let (initial, _) = h.frame(&mut bar, scope(&source, &symbols, &[], 0), Vec::new());
    assert!(initial.entries.is_empty());
    h.ctx
        .memory_mut(|memory| memory.request_focus(initial.segments[2].id));
    h.frame(&mut bar, scope(&source, &symbols, &[], 0), Vec::new());
    h.frame(
        &mut bar,
        scope(&source, &symbols, &[], 0),
        vec![key(egui::Key::Enter)],
    );
    let (visible, _) = h.frame(&mut bar, scope(&source, &symbols, &[], 0), Vec::new());
    assert!(visible.entries.len() < MAX_PAINTED_ROWS);
    let (last, _) = h.frame(
        &mut bar,
        scope(&source, &symbols, &[], 0),
        vec![key(egui::Key::End)],
    );
    assert!(last.entries.len() < MAX_PAINTED_ROWS);
    let (selected, _) = h.frame(
        &mut bar,
        scope(&source, &symbols, &[], 0),
        vec![key(egui::Key::Enter)],
    );
    assert!(
        matches!(selected.actions.as_slice(), [Action::RevealSymbol { index, .. }] if *index == SYMBOL_COUNT - 1)
    );
    assert!(!Popup::is_any_open(&h.ctx));
}

#[test]
fn breadcrumb_메뉴는_이름_키검색과_타임아웃_shift_tab_escape_포커스_복원을_보존한다() {
    let (_, _, source) = document();
    let symbols = symbols();
    let rows = rows();
    let mut h = Harness::new();
    let mut bar = Bar::default();
    let (initial, _) = h.frame(&mut bar, scope(&source, &symbols, &rows, 22), Vec::new());
    let trigger = initial.segments[1].id;
    h.ctx.memory_mut(|memory| memory.request_focus(trigger));
    h.frame(&mut bar, scope(&source, &symbols, &rows, 22), Vec::new());
    h.frame(
        &mut bar,
        scope(&source, &symbols, &rows, 22),
        vec![key(egui::Key::Enter)],
    );
    let (visible, _) = h.frame(&mut bar, scope(&source, &symbols, &rows, 22), Vec::new());
    let (typed, _) = h.frame(
        &mut bar,
        scope(&source, &symbols, &rows, 22),
        vec![egui::Event::Text("c".into())],
    );
    assert!(typed.actions.is_empty());
    assert_eq!(
        h.ctx.memory(|memory| memory.focused()),
        Some(visible.entries[1].id)
    );
    h.frame(
        &mut bar,
        scope(&source, &symbols, &rows, 22),
        vec![key(egui::Key::ArrowDown)],
    );
    assert_eq!(
        h.ctx.memory(|memory| memory.focused()),
        Some(visible.entries[1].id)
    );
    h.time += TYPEAHEAD_DELAY;
    h.frame(
        &mut bar,
        scope(&source, &symbols, &rows, 22),
        vec![egui::Event::Text("o".into())],
    );
    assert_eq!(
        h.ctx.memory(|memory| memory.focused()),
        Some(visible.entries[0].id)
    );
    let shift_tab = egui::Event::Key {
        key: egui::Key::Tab,
        physical_key: Some(egui::Key::Tab),
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::SHIFT,
    };
    h.frame(
        &mut bar,
        scope(&source, &symbols, &rows, 22),
        vec![shift_tab],
    );
    assert_eq!(
        h.ctx.memory(|memory| memory.focused()),
        Some(visible.entries[0].id)
    );
    h.frame(
        &mut bar,
        scope(&source, &symbols, &rows, 22),
        vec![key(egui::Key::Escape)],
    );
    assert!(!Popup::is_any_open(&h.ctx));
    assert_eq!(h.ctx.memory(|memory| memory.focused()), Some(trigger));
}

#[test]
fn breadcrumb_접근성_선택은_실제_현재_메뉴_파일에만_전달된다() {
    let (_, _, source) = document();
    let symbols = symbols();
    let rows = rows();
    let mut h = Harness::new();
    let mut bar = Bar::default();
    let (initial, _) = h.frame(&mut bar, scope(&source, &symbols, &rows, 22), Vec::new());
    h.ctx
        .memory_mut(|memory| memory.request_focus(initial.segments[1].id));
    h.frame(&mut bar, scope(&source, &symbols, &rows, 22), Vec::new());
    h.frame(
        &mut bar,
        scope(&source, &symbols, &rows, 22),
        vec![key(egui::Key::Enter)],
    );
    let (visible, _) = h.frame(&mut bar, scope(&source, &symbols, &rows, 22), Vec::new());
    let action = egui::Event::AccessKitActionRequest(egui::accesskit::ActionRequest {
        action: egui::accesskit::Action::Click,
        target_node: visible.entries[0].id.accesskit_id(),
        target_tree: egui::accesskit::TreeId::ROOT,
        data: None,
    });
    let (selected, _) = h.frame(&mut bar, scope(&source, &symbols, &rows, 22), vec![action]);
    assert!(
        matches!(selected.actions.as_slice(), [Action::OpenFile { source: selected_source, path }] if selected_source == &source && path == "/project/src/other.rs")
    );
}

const ORIGINAL_SCROLLBAR_SIZE: f32 = 10.0;
const ORIGINAL_PADDING_X: f32 = 8.0;
const ORIGINAL_BORDER_WIDTH: f32 = 1.0;
const SCROLLBAR_THUMB: egui::Color32 = egui::Color32::from_rgb(0x21, 0x43, 0x65);
const SCROLLBAR_THUMB_HOVER: egui::Color32 = egui::Color32::from_rgb(0x87, 0x65, 0x43);
const SCROLLBAR_TRACK: egui::Color32 = egui::Color32::from_rgb(0x13, 0x57, 0x9b);
const LONG_PATH_DIRECTORIES: usize = 12;
const LAYOUT_TOLERANCE: f32 = 0.25;
const CARET: usize = 22;

fn filled(output: &egui::FullOutput, fill: egui::Color32) -> Vec<Rect> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) if rect.fill == fill => Some(rect.rect),
            _ => None,
        })
        .collect()
}

fn long_source(source: &Source) -> Source {
    let directories = (0..LONG_PATH_DIRECTORIES)
        .map(|index| format!("directory_segment_{index:02}"))
        .collect::<Vec<_>>()
        .join("/");
    Source {
        path: format!("{ROOT}/{directories}/current.rs"),
        ..source.clone()
    }
}

#[test]
fn breadcrumb_경로가_가로로_넘치면_원본_h_8_overflow_x_auto_border_b처럼_테두리_바로_위_10px_기본_막대가_높이_안에서_자리를_차지하고_항목은_남은_21px의_가운데로_올라간다()
 {
    let (_, _, source) = document();
    let symbols = symbols();
    let rows = rows();
    let mut h = Harness::new();
    taide_native_ui::ui_tokens::Tokens {
        scrollbar_thumb: SCROLLBAR_THUMB,
        scrollbar_thumb_hover: SCROLLBAR_THUMB_HOVER,
        scrollbar_track: SCROLLBAR_TRACK,
        ..taide_native_ui::ui_tokens::Tokens::from_visuals(&egui::Visuals::dark())
    }
    .store(&h.ctx);
    let near = |actual: f32, expected: f32| (actual - expected).abs() <= LAYOUT_TOLERANCE;
    let editor = h.appearance.editor;
    let border = h.appearance.border;
    let strip = |output: &egui::FullOutput| {
        let strips = filled(output, editor)
            .into_iter()
            .filter(|rect| near(rect.height(), HEIGHT))
            .collect::<Vec<_>>();
        let [strip] = strips[..] else {
            panic!("one h-8 bg-editor-background strip: {strips:?}");
        };
        strip
    };
    let mut failures = Vec::new();
    let check_items = |what: &str, shown: &Output, strip: Rect, center: f32| {
        let mut failures = shown
            .segments
            .iter()
            .filter(|segment| !near(segment.rect.center().y, center))
            .map(|segment| {
                format!(
                    "{what}: segment {:?} is off the items-center line {center}",
                    segment.rect
                )
            })
            .collect::<Vec<_>>();
        match shown.segments.first() {
            Some(first) if near(first.rect.left(), strip.left() + ORIGINAL_PADDING_X) => {}
            first => failures.push(format!(
                "{what}: the first segment starts px-2 inside {strip:?}: {:?}",
                first.map(|first| first.rect)
            )),
        }
        failures
    };

    let mut bar = Bar::default();
    let (fitting, painted) = h.frame(&mut bar, scope(&source, &symbols, &rows, CARET), Vec::new());
    let fitting_strip = strip(&painted);
    assert!(
        filled(&painted, SCROLLBAR_THUMB).is_empty(),
        "no bar while the path fits"
    );
    failures.extend(check_items(
        "fitting",
        &fitting,
        fitting_strip,
        fitting_strip.top() + (HEIGHT - ORIGINAL_BORDER_WIDTH) / 2.0,
    ));
    let borders = painted
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::LineSegment { points, stroke } if stroke.color == border => Some(*points),
            _ => None,
        })
        .collect::<Vec<_>>();
    if !borders.iter().any(|[start, end]| {
        near(
            start.y,
            fitting_strip.bottom() - ORIGINAL_BORDER_WIDTH / 2.0,
        ) && near(end.y, start.y)
            && near(start.x, fitting_strip.left())
            && near(end.x, fitting_strip.right())
    }) {
        failures.push(format!(
            "border-b is the last 1px row of the 32px box {fitting_strip:?}: {borders:?}"
        ));
    }

    let long = long_source(&source);
    let (overflowing, painted) =
        h.frame(&mut bar, scope(&long, &symbols, &rows, CARET), Vec::new());
    let strip_rect = strip(&painted);
    let thumbs = filled(&painted, SCROLLBAR_THUMB);
    let [thumb] = thumbs[..] else {
        panic!(
            "one horizontal scrollbar.thumb thumb in the first overflowing frame: {thumbs:?} {strip_rect:?} {failures:#?}"
        );
    };
    let bar_rect = Rect::from_min_max(
        egui::pos2(
            strip_rect.left(),
            strip_rect.bottom() - ORIGINAL_BORDER_WIDTH - ORIGINAL_SCROLLBAR_SIZE,
        ),
        egui::pos2(
            strip_rect.right(),
            strip_rect.bottom() - ORIGINAL_BORDER_WIDTH,
        ),
    );
    if !(near(thumb.top(), bar_rect.top())
        && near(thumb.bottom(), bar_rect.bottom())
        && near(thumb.left(), bar_rect.left()))
    {
        failures.push(format!(
            "the 10px bar sits right above border-b from the left edge: {thumb:?} {bar_rect:?}"
        ));
    }
    let tracks = filled(&painted, SCROLLBAR_TRACK);
    if !tracks.iter().any(|track| {
        near(track.left(), bar_rect.left())
            && near(track.right(), bar_rect.right())
            && near(track.top(), bar_rect.top())
            && near(track.bottom(), bar_rect.bottom())
    }) {
        failures.push(format!(
            "the scrollbar.track track spans the whole strip: {tracks:?} {bar_rect:?}"
        ));
    }
    failures.extend(check_items(
        "overflowing",
        &overflowing,
        strip_rect,
        strip_rect.top() + (HEIGHT - ORIGINAL_BORDER_WIDTH - ORIGINAL_SCROLLBAR_SIZE) / 2.0,
    ));

    let (_, hovered) = h.frame(
        &mut bar,
        scope(&long, &symbols, &rows, CARET),
        vec![egui::Event::PointerMoved(thumb.center())],
    );
    if !filled(&hovered, SCROLLBAR_THUMB_HOVER)
        .iter()
        .any(|rect| near(rect.left(), thumb.left()) && near(rect.top(), thumb.top()))
    {
        failures.push("a hovered thumb is scrollbar.thumbHover".into());
    }

    let (shrunk, painted) = h.frame(&mut bar, scope(&source, &symbols, &rows, CARET), Vec::new());
    let shrunk_strip = strip(&painted);
    if !filled(&painted, SCROLLBAR_THUMB).is_empty()
        || !filled(&painted, SCROLLBAR_THUMB_HOVER).is_empty()
    {
        failures.push("the bar leaves in the frame the path fits again".into());
    }
    failures.extend(check_items(
        "shrunk",
        &shrunk,
        shrunk_strip,
        shrunk_strip.top() + (HEIGHT - ORIGINAL_BORDER_WIDTH) / 2.0,
    ));
    assert!(failures.is_empty(), "{failures:#?}");
}

fn segment_text<'a>(
    output: &'a egui::FullOutput,
    label: &str,
    within: Rect,
) -> &'a egui::epaint::TextShape {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == label && within.contains(text.pos) => {
                Some(text)
            }
            _ => None,
        })
        .unwrap_or_else(|| panic!("{label}"))
}

fn text_color(text: &egui::epaint::TextShape) -> egui::Color32 {
    let color = text.galley.job.sections[0].format.color;
    if color == egui::Color32::PLACEHOLDER {
        text.fallback_color
    } else {
        color
    }
}

#[test]
fn 마지막_구간은_원본_font_medium이고_나머지_구간은_보통_굵기다() {
    let (_, _, source) = document();
    let rows = rows();
    let mut h = Harness::new();
    let mut definitions = egui::FontDefinitions::default();
    let medium = egui::FontFamily::Name(taide_native_ui::font_families::MEDIUM_FAMILY.into());
    let faces = definitions.families[&egui::FontFamily::Proportional].clone();
    definitions.families.insert(medium.clone(), faces);
    h.ctx.set_fonts(definitions);
    let mut bar = Bar::default();
    h.frame(&mut bar, scope(&source, &[], &rows, CARET), Vec::new());
    let (shown, output) = h.frame(&mut bar, scope(&source, &[], &rows, CARET), Vec::new());
    let last = shown.segments.len() - 1;
    for (index, label) in source.path[ROOT.len() + 1..].split('/').enumerate() {
        let text = segment_text(&output, label, shown.segments[index].rect);
        assert_eq!(
            text.galley.job.sections[0].format.font_id.family,
            if index == last {
                medium.clone()
            } else {
                egui::FontFamily::Proportional
            },
            "{label}"
        );
    }
}

#[test]
fn 구간_hover는_원본_rounded_sm_4px과_사이드바_항목_hover_색이고_글자는_app_foreground로_바뀐다() {
    const HOVER_RADIUS: u8 = 4;
    const HOVER: egui::Color32 = egui::Color32::from_rgb(1, 2, 3);
    const FOREGROUND: egui::Color32 = egui::Color32::from_rgb(4, 5, 6);
    let (_, _, source) = document();
    let rows = rows();
    let mut h = Harness::new();
    h.appearance.breadcrumb_hover = HOVER;
    h.appearance.foreground = FOREGROUND;
    let mut bar = Bar::default();
    let (shown, output) = h.frame(&mut bar, scope(&source, &[], &rows, CARET), Vec::new());
    let first = shown.segments[0].rect;
    let label = source.path[ROOT.len() + 1..].split('/').next().unwrap();
    assert_eq!(
        text_color(segment_text(&output, label, first)),
        h.appearance.muted
    );
    h.frame(
        &mut bar,
        scope(&source, &[], &rows, CARET),
        vec![egui::Event::PointerMoved(first.center())],
    );
    let (_, output) = h.frame(&mut bar, scope(&source, &[], &rows, CARET), Vec::new());
    let backgrounds = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) if rect.fill == HOVER => Some((rect.rect, rect.corner_radius)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert_eq!(
        backgrounds,
        [(first, egui::CornerRadius::same(HOVER_RADIUS))]
    );
    assert_eq!(
        text_color(segment_text(&output, label, first)),
        h.appearance.foreground
    );
}
