#![cfg(all(feature = "native-host", feature = "inspection"))]

use egui::{
    Color32, Context, Event, FontId, Id, Modifiers, PointerButton, Pos2, RawInput, Rect, Response,
    Ui, UiBuilder, pos2, vec2,
};
use std::cell::Cell;
use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::view::{ViewId, ViewKey};
use taide_native_ui::editor_surface::{
    EditorAppearance, EditorBoundary, EditorPresentation, EditorRequest, FoldControl,
    FoldControlPainter, NativeEditor,
};
use taide_native_ui::error_boundary::{FallbackColors, Region, inject_instance_panic};

const SCREEN: [f32; 2] = [800.0, 300.0];
const TAB_BAR_HEIGHT: f32 = 30.0;
const PANES: usize = 2;
const FONT_SIZE: f32 = 14.0;
const LINE_HEIGHT: f32 = 20.0;
const PADDING: f32 = 8.0;
const DOCUMENT_LIMIT: usize = 2;
const VIEW_LIMIT: usize = 4;
const HISTORY_LIMIT: usize = 16;
const BYTE_LIMIT: usize = 4096;
const FRAME_SECONDS: f64 = 0.1;
const DISCARDED_FRAME_PASSES: usize = 2;
const PIXEL_SNAP_TOLERANCE: f32 = 0.5;
const SECOND_ROW_CENTER: f32 = 1.5;
const CLICK: Pos2 = pos2(300.0, TAB_BAR_HEIGHT + LINE_HEIGHT * SECOND_ROW_CENTER);
const TAB_BAR: &str = "synthetic-tab-bar";
const LEFT_TEXT: &str = "left first\nleft second\nleft third";
const LEFT_SECOND_LINE_END: usize = "left first\nleft second".len();
const RIGHT_TEXT: &str = "right first\nright second";
const RIGHT_FIRST_LINE: &str = "right first";
const TYPED: &str = "x";
const RIGHT_TYPED: &str = "y";
const LABEL_KEY: &str = "errorBoundary.editorArea";
const DESCRIPTION_KEY: &str = "errorBoundary.description";
const RETRY_KEY: &str = "common.retry";
const PANIC_MESSAGE: &str = "synthetic native error boundary panic in EditorArea";
const COLORS: FallbackColors = FallbackColors {
    background: Color32::BLACK,
    foreground: Color32::WHITE,
    muted: Color32::GRAY,
};
const FOLDED_TEXT: &str = "left first\n    left second\nleft third";
const FOLDED_SECOND_LINE_END: usize = "left first\n    left second".len();
const GUTTER_HOVER: Pos2 = pos2(2.0, TAB_BAR_HEIGHT + LINE_HEIGHT / 2.0);
const FOLD_CONTROL_FADE_FRAMES: usize = 10;
const FOLD_CONTROL_PANIC: &str = "synthetic fold control paint panic";

struct Workspace {
    context: Context,
    store: EditorStore,
    views: [ViewId; PANES],
    time: f64,
    folding: bool,
    is_fold_control_panicking: bool,
    fold_control_calls: Cell<usize>,
}

struct Drawn {
    passes: Vec<[bool; PANES]>,
    ids: [Option<Id>; PANES],
    output: egui::FullOutput,
}

fn pane_rect(index: usize) -> Rect {
    let width = SCREEN[0] / PANES as f32;
    Rect::from_min_max(
        pos2(width * index as f32, TAB_BAR_HEIGHT),
        pos2(width * (index + 1) as f32, SCREEN[1]),
    )
}

fn pane_instance(index: usize) -> Id {
    Id::new(("synthetic-editor-pane", index))
}

fn editor() -> NativeEditor {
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
            current_line: Color32::DARK_GRAY,
            line_numbers: true,
            indent: "    ".into(),
        },
    }
}

fn open(store: &mut EditorStore, path: &str, text: &str) -> ViewId {
    let document = store
        .open_file(
            path.into(),
            OpenedFile {
                path: path.into(),
                content: text.into(),
                language_id: "plaintext".into(),
                byte_size: u32::try_from(text.len()).unwrap(),
                line_count: 1,
                tier: FileSizeTier::Normal,
                read_only: false,
                encoding_lossy: false,
                modified_ms: 1.0,
                editor_config: EditorConfigOptions::default(),
            },
        )
        .unwrap();
    store
        .attach_view(
            ViewKey {
                window: "main".into(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            document,
        )
        .unwrap()
}

fn workspace() -> Workspace {
    workspace_with(LEFT_TEXT)
}

fn workspace_with(left_text: &str) -> Workspace {
    let mut store = EditorStore::new(EditorLimits {
        max_documents: DOCUMENT_LIMIT,
        max_views: VIEW_LIMIT,
        max_undo_groups: HISTORY_LIMIT,
        max_document_bytes: BYTE_LIMIT,
    })
    .unwrap();
    let views = [
        open(&mut store, "/synthetic/left.txt", left_text),
        open(&mut store, "/synthetic/right.txt", RIGHT_TEXT),
    ];
    let context = Context::default();
    context.enable_accesskit();
    Workspace {
        context,
        store,
        views,
        time: 0.0,
        folding: false,
        is_fold_control_panicking: false,
        fold_control_calls: Cell::new(0),
    }
}

impl Workspace {
    fn draw(&mut self, focus: [bool; PANES], events: Vec<Event>) -> Drawn {
        self.time += FRAME_SECONDS;
        let mut presentation = EditorPresentation::default();
        presentation.options.folding = self.folding;
        let is_fold_control_panicking = self.is_fold_control_panicking;
        let fold_control_calls = &self.fold_control_calls;
        let views = self.views;
        let store = &mut self.store;
        let mut passes = Vec::new();
        let mut ids = [None; PANES];
        let mut output = self.context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(SCREEN[0], SCREEN[1]))),
                time: Some(self.time),
                events,
                ..Default::default()
            },
            |ui| {
                ui.put(
                    Rect::from_min_size(Pos2::ZERO, vec2(SCREEN[0], TAB_BAR_HEIGHT)),
                    egui::Label::new(TAB_BAR),
                );
                let mut shown = [false; PANES];
                for (index, view) in views.into_iter().enumerate() {
                    ui.scope_builder(
                        UiBuilder::new()
                            .id_salt(pane_instance(index))
                            .max_rect(pane_rect(index)),
                        |ui| {
                            ids[index] = Some(ui.make_persistent_id(("native-code-editor", view)));
                            let mut fold_control = |_: &Ui, _: FoldControl| {
                                fold_control_calls.set(fold_control_calls.get() + 1);
                                assert!(
                                    !(is_fold_control_panicking && index == 0),
                                    "{FOLD_CONTROL_PANIC}"
                                );
                            };
                            let output = editor()
                                .show_request_bounded(
                                    ui,
                                    store,
                                    view,
                                    EditorRequest {
                                        request_focus: focus[index],
                                        keymap: |_: &Ui, _: &Event, _: bool| false,
                                        route: |_: &Response| None,
                                        presentation: &presentation,
                                        tokens: |_: &EditorStore| None,
                                        language: None,
                                        decorations: &[],
                                        fold_commands: &[],
                                        fold_controls: Some(
                                            &mut fold_control as &mut FoldControlPainter,
                                        ),
                                        problems: None,
                                        locations: None,
                                        documentation: None,
                                        documentation_commands: &[],
                                        completion: None,
                                        completion_commands: &[],
                                        syntax_folds: None,
                                    },
                                    |_, _, _, _, _| false,
                                    None,
                                    None,
                                    None,
                                    None,
                                    EditorBoundary {
                                        instance: pane_instance(index),
                                        colors: COLORS,
                                        text: &|key: &str| key.to_owned(),
                                    },
                                )
                                .unwrap();
                            if let Some(output) = output {
                                assert!(output.errors.is_empty(), "{:?}", output.errors);
                                shown[index] = true;
                            }
                        },
                    );
                }
                passes.push(shown);
            },
        );
        output.textures_delta.clear();
        Drawn {
            passes,
            ids,
            output,
        }
    }

    fn text(&self, index: usize) -> String {
        self.snapshot(index).rope.to_string()
    }

    fn snapshot(&self, index: usize) -> taide_native_editor::document::DocumentSnapshot {
        let document = self.store.views().get(self.views[index]).unwrap().document;
        self.store.documents().snapshot(document).unwrap()
    }

    fn head(&self, index: usize) -> usize {
        let view = self.store.views().get(self.views[index]).unwrap();
        view.selection.selections[view.selection.primary].head
    }

    fn is_mounted(&self, drawn: &Drawn, index: usize) -> bool {
        NativeEditor::is_body_focus_target(&self.context, drawn.ids[index].unwrap())
    }
}

fn press(position: Pos2) -> Vec<Event> {
    vec![
        Event::PointerMoved(position),
        Event::PointerButton {
            pos: position,
            button: PointerButton::Primary,
            pressed: true,
            modifiers: Modifiers::NONE,
        },
    ]
}

fn click(position: Pos2) -> Vec<Event> {
    press(position)
        .into_iter()
        .chain([Event::PointerButton {
            pos: position,
            button: PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }])
        .collect()
}

fn texts(output: &egui::FullOutput) -> Vec<String> {
    output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) => Some(text.galley.text().to_owned()),
            _ => None,
        })
        .collect()
}

fn alert(output: &egui::FullOutput) -> Option<(Rect, bool, Option<String>, Option<String>)> {
    let update = output.platform_output.accesskit_update.as_ref()?;
    update.nodes.iter().find_map(|(id, node)| {
        (node.role() == egui::accesskit::Role::Alert).then(|| {
            let bounds = node.bounds()?;
            Some((
                Rect::from_min_max(
                    pos2(bounds.x0 as f32, bounds.y0 as f32),
                    pos2(bounds.x1 as f32, bounds.y1 as f32),
                ),
                update.focus == *id,
                node.label().map(str::to_owned),
                node.description().map(str::to_owned),
            ))
        })?
    })
}

fn retry_button(output: &egui::FullOutput) -> Rect {
    let update = output.platform_output.accesskit_update.as_ref().unwrap();
    update
        .nodes
        .iter()
        .find_map(|(_, node)| {
            (node.label() == Some(RETRY_KEY)).then(|| {
                node.bounds().map(|bounds| {
                    Rect::from_min_max(
                        pos2(bounds.x0 as f32, bounds.y0 as f32),
                        pos2(bounds.x1 as f32, bounds.y1 as f32),
                    )
                })
            })?
        })
        .expect("retry is a button")
}

fn assert_left_fallback(output: &egui::FullOutput) {
    let shown = texts(output);
    for key in [
        LABEL_KEY,
        DESCRIPTION_KEY,
        RETRY_KEY,
        TAB_BAR,
        RIGHT_FIRST_LINE,
    ] {
        assert!(shown.iter().any(|text| text == key), "{key}: {shown:?}");
    }
    let (bounds, is_focused, label, description) = alert(output).expect("fallback is an alert");
    assert!((bounds.min - pane_rect(0).min).length() < PIXEL_SNAP_TOLERANCE);
    assert!((bounds.max - pane_rect(0).max).length() < PIXEL_SNAP_TOLERANCE);
    assert!(is_focused);
    assert_eq!(label.as_deref(), Some(LABEL_KEY));
    assert_eq!(description.as_deref(), Some(DESCRIPTION_KEY));
}

fn typed_and_pressed(workspace: &mut Workspace, is_panicking: bool) -> Drawn {
    assert_eq!(
        workspace.draw([true, false], Vec::new()).passes,
        [[true; PANES]]
    );
    if is_panicking {
        inject_instance_panic(&workspace.context, Region::EditorArea, pane_instance(0));
    }
    let events = std::iter::once(Event::Text(TYPED.into()))
        .chain(press(CLICK))
        .collect();
    workspace.draw([false; PANES], events)
}

#[test]
fn 편집기_그리기_panic은_입력_단계의_편집만_남기고_그_pass의_포인터_선택을_버리며_fallback을_보인다()
 {
    let mut control = workspace();
    let shown = typed_and_pressed(&mut control, false);
    assert_eq!(shown.passes, [[true; PANES]]);
    assert_eq!(control.head(0), TYPED.len() + LEFT_SECOND_LINE_END);

    let mut workspace = workspace();
    let before = workspace.snapshot(0);
    let drawn = typed_and_pressed(&mut workspace, true);

    assert_eq!(drawn.passes.len(), DISCARDED_FRAME_PASSES);
    assert!(drawn.passes.iter().all(|shown| *shown == [false, true]));
    let after = workspace.snapshot(0);
    assert_eq!(workspace.text(0), format!("{TYPED}{LEFT_TEXT}"));
    assert_eq!(workspace.text(0), control.text(0));
    assert_eq!(after.revision, before.revision + 1);
    assert_eq!(after.revision, control.snapshot(0).revision);
    assert!(after.dirty);
    assert_eq!(after.dirty, control.snapshot(0).dirty);
    assert_eq!(workspace.head(0), TYPED.len());
    assert_left_fallback(&drawn.output);
    assert!(
        texts(&drawn.output)
            .iter()
            .any(|text| text.contains(PANIC_MESSAGE)),
        "development builds show the stack"
    );

    let document = workspace
        .store
        .views()
        .get(workspace.views[0])
        .unwrap()
        .document;
    workspace.store.undo(document).unwrap();
    assert_eq!(workspace.text(0), LEFT_TEXT);
}

#[test]
fn 한_pane의_편집기_panic_뒤에도_다른_pane_편집기와_탭_바는_그려지고_입력을_받는다() {
    let mut workspace = workspace();
    typed_and_pressed(&mut workspace, true);
    let drawn = workspace.draw([false; PANES], Vec::new());
    assert_eq!(drawn.passes, [[false, true]]);
    assert_left_fallback(&drawn.output);
    assert!(workspace.is_mounted(&drawn, 1));

    let drawn = workspace.draw([false, true], vec![Event::Text(RIGHT_TYPED.into())]);
    assert_eq!(drawn.passes, [[false, true]]);
    assert_eq!(workspace.text(1), format!("{RIGHT_TYPED}{RIGHT_TEXT}"));
    assert_eq!(workspace.text(0), format!("{TYPED}{LEFT_TEXT}"));
}

#[test]
fn 재시도는_편집기_위젯_상태를_새로_mount하고_공유_문서와_선택은_유지한다() {
    let mut workspace = workspace();
    let drawn = workspace.draw([true, false], Vec::new());
    assert!(workspace.is_mounted(&drawn, 0));
    inject_instance_panic(&workspace.context, Region::EditorArea, pane_instance(0));
    let drawn = workspace.draw([false; PANES], vec![Event::Text(TYPED.into())]);
    assert!(!workspace.is_mounted(&drawn, 0));
    let drawn = workspace.draw([false; PANES], Vec::new());
    assert!(!workspace.is_mounted(&drawn, 0));
    let retry = retry_button(&drawn.output);
    assert!(pane_rect(0).contains_rect(retry));

    let drawn = workspace.draw([false; PANES], click(retry.center()));
    assert_eq!(drawn.passes, [[false, true]]);
    let drawn = workspace.draw([false; PANES], Vec::new());
    assert_eq!(drawn.passes, [[true; PANES]]);
    assert!(workspace.is_mounted(&drawn, 0));
    assert!(alert(&drawn.output).is_none());
    assert_eq!(workspace.text(0), format!("{TYPED}{LEFT_TEXT}"));
    assert_eq!(workspace.head(0), TYPED.len());
}

#[test]
fn 경계_안_편집기의_포인터와_키_입력은_같은_frame의_선택과_캐럿_ime_위치에_반영된다() {
    let mut workspace = workspace();
    let drawn = workspace.draw([true, false], Vec::new());
    let caret = drawn.output.platform_output.ime.unwrap().cursor_rect;
    assert!(pane_rect(0).contains_rect(caret), "{caret:?}");

    let drawn = workspace.draw([false; PANES], click(CLICK));
    assert_eq!(drawn.passes, [[true; PANES]]);
    assert_eq!(workspace.head(0), LEFT_SECOND_LINE_END);
    let pressed = drawn.output.platform_output.ime.unwrap().cursor_rect;
    assert!(
        (pressed.top() - caret.top() - LINE_HEIGHT).abs() < PIXEL_SNAP_TOLERANCE,
        "{caret:?} {pressed:?}"
    );

    let drawn = workspace.draw([false; PANES], vec![Event::Text(TYPED.into())]);
    assert_eq!(drawn.passes, [[true; PANES]]);
    assert_eq!(workspace.head(0), LEFT_SECOND_LINE_END + TYPED.len());
    let typed = drawn.output.platform_output.ime.unwrap().cursor_rect;
    assert!(typed.left() > pressed.left());
    assert!((typed.top() - pressed.top()).abs() < PIXEL_SNAP_TOLERANCE);
}

fn hovered_then_typed_and_pressed(workspace: &mut Workspace, is_panicking: bool) -> Drawn {
    workspace.folding = true;
    assert_eq!(
        workspace.draw([true, false], Vec::new()).passes,
        [[true; PANES]]
    );
    workspace.draw([false; PANES], vec![Event::PointerMoved(GUTTER_HOVER)]);
    for _ in 0..FOLD_CONTROL_FADE_FRAMES {
        workspace.draw([false; PANES], Vec::new());
    }
    workspace.fold_control_calls.set(0);
    workspace.is_fold_control_panicking = is_panicking;
    let events = std::iter::once(Event::Text(TYPED.into()))
        .chain(press(CLICK))
        .collect();
    workspace.draw([false; PANES], events)
}

#[test]
fn 그리기_단계_중간의_실제_panic은_그때까지_기록한_포인터_쓰기를_버리고_입력_편집만_남긴다() {
    let mut control = workspace_with(FOLDED_TEXT);
    let shown = hovered_then_typed_and_pressed(&mut control, false);
    assert_eq!(shown.passes, [[true; PANES]]);
    assert!(control.fold_control_calls.get() > 0);
    assert_eq!(control.head(0), TYPED.len() + FOLDED_SECOND_LINE_END);

    let mut workspace = workspace_with(FOLDED_TEXT);
    let before = workspace.snapshot(0);
    let drawn = hovered_then_typed_and_pressed(&mut workspace, true);
    assert_eq!(drawn.passes.len(), DISCARDED_FRAME_PASSES);
    assert!(drawn.passes.iter().all(|shown| *shown == [false, true]));
    assert_eq!(workspace.text(0), format!("{TYPED}{FOLDED_TEXT}"));
    assert_eq!(workspace.snapshot(0).revision, before.revision + 1);
    assert_eq!(workspace.head(0), TYPED.len());
    assert!(!workspace.is_mounted(&drawn, 0));
    assert_left_fallback(&drawn.output);
    assert!(
        texts(&drawn.output)
            .iter()
            .any(|text| text.contains(FOLD_CONTROL_PANIC)),
        "development builds show the stack"
    );
}
