#![cfg(feature = "native-host")]

use std::sync::Arc;

use egui::{
    Color32, Context, CursorIcon, Event, FontId, Id, Modifiers, PointerButton, Pos2, RawInput,
    Rect, pos2, vec2,
};
use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::decoration::{
    Decoration, DecorationKind, DecorationLayer, InlineStyle, Stickiness,
};
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::view::{Selection, SelectionSet, ViewId, ViewKey};
use taide_native_ui::editor_color_decorators::ColorDecorations;
use taide_native_ui::editor_geometry::EditorGeometry;
use taide_native_ui::editor_minimap::EditorMinimapColors;
use taide_native_ui::editor_overview::OverviewColors;
use taide_native_ui::editor_surface::{
    EditorAppearance, EditorPresentation, EditorRequest, ExtraZone, NativeEditor, SurfaceExtras,
};

const TEXT: &str = "abc def\nghi jkl\nmno pqr";
const INSIDE_DEF: usize = 5;
const PQR: usize = 20;
const FIRST_LINE_END: usize = 7;
const FOLDING_TEXT: &str = "a\n    Z\n    B\nC";
const FOLDED_LINES: std::ops::Range<usize> = 2..13;
const LAST_LINE: usize = 14;
const SCREEN: egui::Vec2 = vec2(800.0, 400.0);
const FONT_SIZE: f32 = 14.0;
const LINE_HEIGHT: f32 = 20.0;
const PADDING: f32 = 8.0;
const DOCUMENT_LIMIT: usize = 1;
const VIEW_LIMIT: usize = 1;
const HISTORY_LIMIT: usize = 16;
const BYTE_LIMIT: usize = 64 * 1024;
const FRAME_STEP: f64 = 1.0 / 60.0;
const CHARACTER_INSET: f32 = 1.0;
const GUTTER_INSET: f32 = 4.0;
const EDGE_INSET: f32 = 2.0;
const AFTER_LINE_END: f32 = 200.0;
const BELOW_LINES: f32 = 300.0;
const OUTSIDE: f32 = 50.0;
const OVERLAY: &str = "mouse-cursor-overlay";
const OVERLAY_SIZE: egui::Vec2 = vec2(60.0, 30.0);
const LONG_LINE: usize = 200;
const TALL_LINE_COUNT: usize = 40;
const ZONE_LINES: f32 = 2.0;
const PLACEHOLDER_INSET: f32 = 4.0;
const COLOR_TEXT: &str = "color: #ff0000;";
const COLOR: &str = "#ff0000";
const RED: [u8; 4] = [255, 0, 0, 255];
const SWATCH_MARGIN_INSET: f32 = 1.0;

struct Fixture {
    context: Context,
    store: EditorStore,
    view: ViewId,
    editor: NativeEditor,
    presentation: EditorPresentation,
    extras: SurfaceExtras,
    body: Option<Id>,
    time: f64,
    geometry: Option<EditorGeometry>,
    cursor: CursorIcon,
    overlay: Option<Rect>,
}

fn tall_text() -> String {
    ["abc def".to_owned(), "x".repeat(LONG_LINE)]
        .into_iter()
        .chain((2..TALL_LINE_COUNT).map(|line| format!("row {line:02}")))
        .collect::<Vec<_>>()
        .join("\n")
}

impl Fixture {
    fn new(text: &str, read_only: bool) -> Self {
        Self::with(
            text,
            read_only,
            EditorPresentation::default(),
            SurfaceExtras::default(),
        )
    }

    fn with(
        text: &str,
        read_only: bool,
        presentation: EditorPresentation,
        extras: SurfaceExtras,
    ) -> Self {
        let mut store = EditorStore::new(EditorLimits {
            max_documents: DOCUMENT_LIMIT,
            max_views: VIEW_LIMIT,
            max_undo_groups: HISTORY_LIMIT,
            max_document_bytes: BYTE_LIMIT,
        })
        .unwrap();
        let document = store
            .open_file(
                "/synthetic/cursor.txt".into(),
                OpenedFile {
                    path: "/synthetic/cursor.txt".into(),
                    byte_size: u32::try_from(text.len()).unwrap(),
                    content: text.into(),
                    language_id: "plaintext".into(),
                    line_count: u32::try_from(text.split('\n').count()).unwrap(),
                    tier: FileSizeTier::Normal,
                    read_only,
                    encoding_lossy: false,
                    modified_ms: 1.0,
                    editor_config: EditorConfigOptions::default(),
                },
            )
            .unwrap();
        let view = store
            .attach_view(
                ViewKey {
                    window: "main".into(),
                    pane: PaneId::new(),
                    tab: TabId::new(),
                },
                document,
            )
            .unwrap();
        let mut fixture = Self {
            context: Context::default(),
            store,
            view,
            editor: NativeEditor {
                appearance: EditorAppearance {
                    font: FontId::monospace(FONT_SIZE),
                    line_height: LINE_HEIGHT,
                    horizontal_padding: PADDING,
                    background: Color32::BLACK,
                    foreground: Color32::WHITE,
                    muted: Color32::GRAY,
                    selection: Color32::BLUE,
                    cursor: Color32::WHITE,
                    current_line: Color32::TRANSPARENT,
                    line_numbers: true,
                    indent: "    ".into(),
                },
            },
            presentation,
            extras,
            body: None,
            time: 0.0,
            geometry: None,
            cursor: CursorIcon::Default,
            overlay: None,
        };
        fixture.frame(Vec::new());
        fixture
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.time += FRAME_STEP;
        let mut geometry = None;
        let mut output = self.context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
                time: Some(self.time),
                events: std::iter::once(Event::ModifiersChanged(Modifiers::NONE))
                    .chain(events)
                    .collect(),
                ..Default::default()
            },
            |ui| {
                let shown = self
                    .editor
                    .show_request_with_extras(
                        ui,
                        &mut self.store,
                        self.view,
                        EditorRequest {
                            request_focus: self.body.is_none(),
                            keymap: |_: &egui::Ui, _: &Event, _: bool| false,
                            route: |_: &egui::Response| None,
                            presentation: &self.presentation,
                            tokens: |_: &EditorStore| None,
                            language: None,
                            decorations: &[],
                            fold_commands: &[],
                            syntax_folds: None,
                            documentation: None,
                            documentation_commands: &[],
                            completion: None,
                            completion_commands: &[],
                            fold_controls: None,
                            problems: None,
                            locations: None,
                        },
                        |_, _, _, _, _| false,
                        &self.extras,
                    )
                    .unwrap();
                self.body = Some(shown.response.id);
                geometry = Some(shown.geometry);
                if let Some(overlay) = self.overlay {
                    egui::Area::new(Id::new(OVERLAY))
                        .order(egui::Order::Foreground)
                        .fixed_pos(overlay.min)
                        .show(ui.ctx(), |ui| ui.allocate_space(overlay.size()));
                }
            },
        );
        output.textures_delta.clear();
        self.geometry = geometry;
        self.cursor = output.platform_output.cursor_icon;
    }

    fn geometry(&self) -> &EditorGeometry {
        self.geometry.as_ref().unwrap()
    }

    fn point(&self, byte: usize) -> Pos2 {
        let caret = self.geometry().caret_rect(byte).unwrap();
        pos2(caret.left() + CHARACTER_INSET, caret.center().y)
    }

    fn hover(&mut self, position: Pos2) -> CursorIcon {
        self.frame(vec![Event::PointerMoved(position)]);
        self.frame(Vec::new());
        self.cursor
    }

    fn button(&mut self, position: Pos2, pressed: bool) {
        self.frame(vec![
            Event::PointerMoved(position),
            Event::PointerButton {
                pos: position,
                button: PointerButton::Primary,
                pressed,
                modifiers: Modifiers::NONE,
            },
        ]);
    }

    fn line_number(&self, byte: usize) -> Pos2 {
        pos2(
            self.geometry().gutter_rect.left() + GUTTER_INSET,
            self.point(byte).y,
        )
    }
}

#[test]
fn 글자_영역과_줄끝_뒤와_마지막_줄_아래는_i자이고_줄_번호는_화살표다() {
    for read_only in [false, true] {
        let mut fixture = Fixture::new(TEXT, read_only);
        let rect = fixture.geometry().rect;
        assert_eq!(
            fixture.hover(fixture.point(INSIDE_DEF)),
            CursorIcon::Text,
            "read_only={read_only}"
        );
        let after_line = pos2(
            fixture.point(FIRST_LINE_END).x + AFTER_LINE_END,
            fixture.point(FIRST_LINE_END).y,
        );
        assert_eq!(fixture.hover(after_line), CursorIcon::Text);
        let below_lines = pos2(fixture.point(INSIDE_DEF).x, rect.top() + BELOW_LINES);
        assert_eq!(fixture.hover(below_lines), CursorIcon::Text);
        let right_edge = pos2(rect.right() - EDGE_INSET, fixture.point(INSIDE_DEF).y);
        assert_eq!(fixture.hover(right_edge), CursorIcon::Text);
        assert_eq!(fixture.hover(fixture.line_number(PQR)), CursorIcon::Default);
    }
}

#[test]
fn 필요한_스크롤바_띠와_minimap과_overview_띠는_화살표다() {
    let text = tall_text();
    let mut fixture = Fixture::new(&text, false);
    let rect = fixture.geometry().rect;
    let middle = fixture.point(INSIDE_DEF).x;
    assert_eq!(
        fixture.hover(pos2(rect.right() - EDGE_INSET, rect.center().y)),
        CursorIcon::Default
    );
    assert_eq!(
        fixture.hover(pos2(middle, rect.bottom() - EDGE_INSET)),
        CursorIcon::Default
    );
    assert_eq!(
        fixture.hover(pos2(middle, rect.center().y)),
        CursorIcon::Text
    );

    let mut presentation = EditorPresentation::default();
    presentation.options.minimap = true;
    presentation.options.minimap_colors = Some(EditorMinimapColors {
        background: Color32::BLACK,
        selection: Color32::BLUE,
        slider: Color32::GRAY,
        slider_hover: Color32::LIGHT_GRAY,
        slider_active: Color32::WHITE,
    });
    presentation.options.overview_colors = Some(OverviewColors {
        error: Color32::RED,
        warning: Color32::YELLOW,
        information: Color32::BLUE,
        find: Color32::GREEN,
        minimap_find: Color32::GREEN,
        bracket: Color32::GRAY,
        border: Color32::TRANSPARENT,
    });
    let mut fixture = Fixture::with(&text, false, presentation, SurfaceExtras::default());
    fixture.frame(Vec::new());
    let minimap = fixture.geometry().minimap_rect.unwrap();
    assert_eq!(fixture.hover(minimap.center()), CursorIcon::Default);
    assert_eq!(
        fixture.hover(pos2(rect.right() - EDGE_INSET, rect.center().y)),
        CursorIcon::Default
    );
    assert_eq!(
        fixture.hover(pos2(minimap.left() - EDGE_INSET, rect.center().y)),
        CursorIcon::Text
    );
}

#[test]
fn 다른_층과_같은_층_위젯이_글자를_덮으면_i자를_내지_않는다() {
    let mut fixture = Fixture::new(TEXT, false);
    let target = fixture.point(PQR);
    assert_eq!(fixture.hover(target), CursorIcon::Text);
    fixture.overlay = Some(Rect::from_center_size(target, OVERLAY_SIZE));
    fixture.frame(Vec::new());
    assert_eq!(fixture.hover(target), CursorIcon::Default);

    fixture.overlay = None;
    fixture.presentation.options.overlay_widgets =
        vec![Rect::from_center_size(target, OVERLAY_SIZE)];
    fixture.frame(Vec::new());
    assert_eq!(fixture.hover(target), CursorIcon::Default);
    assert_eq!(fixture.hover(fixture.point(INSIDE_DEF)), CursorIcon::Text);
}

#[test]
fn 글자를_눌러_끄는_동안_편집기_밖과_줄_번호_위에서도_i자를_유지하고_놓으면_되돌린다() {
    let mut fixture = Fixture::new(TEXT, false);
    let rect = fixture.geometry().rect;
    let start = fixture.point(INSIDE_DEF);
    let line_number = fixture.line_number(PQR);
    fixture.button(start, true);
    fixture.frame(vec![Event::PointerMoved(fixture.point(PQR))]);
    assert_eq!(fixture.cursor, CursorIcon::Text);
    fixture.frame(vec![Event::PointerMoved(pos2(
        start.x,
        rect.bottom() + OUTSIDE,
    ))]);
    assert_eq!(fixture.cursor, CursorIcon::Text);
    fixture.frame(vec![Event::PointerMoved(line_number)]);
    assert_eq!(fixture.cursor, CursorIcon::Text);
    fixture.button(line_number, false);
    assert_eq!(fixture.hover(line_number), CursorIcon::Default);
}

#[test]
fn 접기_머리의_접기_칸과_접힌_자리표시는_손가락이고_머리가_아닌_줄의_접기_칸은_화살표다() {
    let mut presentation = EditorPresentation::default();
    presentation.options.folding = true;
    let mut fixture = Fixture::with(FOLDING_TEXT, false, presentation, SurfaceExtras::default());
    fixture.frame(Vec::new());
    let fold_column = fixture.geometry().gutter_rect.right() - EDGE_INSET;
    assert_eq!(
        fixture.hover(pos2(fold_column, fixture.point(0).y)),
        CursorIcon::PointingHand
    );
    assert_eq!(
        fixture.hover(pos2(fold_column, fixture.point(LAST_LINE).y)),
        CursorIcon::Default
    );

    let state = fixture.store.views().get(fixture.view).unwrap().clone();
    fixture
        .store
        .set_view_state(
            fixture.view,
            SelectionSet {
                primary: 0,
                selections: vec![Selection {
                    anchor: LAST_LINE,
                    head: LAST_LINE,
                }],
            },
            state.scroll,
            vec![FOLDED_LINES],
        )
        .unwrap();
    fixture.frame(Vec::new());
    let line_end = fixture.geometry().caret_rect(1).unwrap();
    let placeholder = pos2(line_end.right() + PLACEHOLDER_INSET, line_end.center().y);
    assert_eq!(fixture.hover(placeholder), CursorIcon::PointingHand);
    assert_eq!(fixture.hover(fixture.point(LAST_LINE)), CursorIcon::Text);
}

#[test]
fn 접기_칸을_덮은_위젯에서_시작한_누름은_줄을_접지_않는다() {
    let mut presentation = EditorPresentation::default();
    presentation.options.folding = true;
    let mut fixture = Fixture::with(FOLDING_TEXT, false, presentation, SurfaceExtras::default());
    fixture.frame(Vec::new());
    let position = pos2(
        fixture.geometry().gutter_rect.right() - EDGE_INSET,
        fixture.point(0).y,
    );
    let widget = Rect::from_center_size(position, OVERLAY_SIZE);
    for (widgets, folds) in [(vec![widget], 0), (Vec::new(), 1)] {
        fixture.presentation.options.overlay_widgets = widgets;
        fixture.frame(Vec::new());
        fixture.button(position, true);
        fixture.button(position, false);
        fixture.frame(Vec::new());
        let view = fixture.store.views().get(fixture.view).unwrap();
        assert_eq!(view.folds.len(), folds);
    }
}

#[test]
fn 줄_사이_view_zone은_글자_층이_덮어_i자이고_거터는_화살표다() {
    let mut fixture = Fixture::with(
        TEXT,
        false,
        EditorPresentation::default(),
        SurfaceExtras {
            zones: vec![ExtraZone {
                after_line: Some(0),
                height: ZONE_LINES * LINE_HEIGHT,
            }],
            ..Default::default()
        },
    );
    fixture.frame(Vec::new());
    let zone_y = fixture.point(0).y + LINE_HEIGHT * (1.0 + ZONE_LINES) / 2.0;
    assert_eq!(
        fixture.hover(pos2(fixture.point(INSIDE_DEF).x, zone_y)),
        CursorIcon::Text
    );
    assert_eq!(
        fixture.hover(pos2(
            fixture.geometry().gutter_rect.left() + GUTTER_INSET,
            zone_y
        )),
        CursorIcon::Default
    );
}

#[test]
fn 인라인_색_장식_상자는_손가락이고_상자_옆_여백과_색_글자는_i자다() {
    let mut fixture = Fixture::new(COLOR_TEXT, false);
    let document = fixture.store.views().get(fixture.view).unwrap().document;
    let revision = fixture
        .store
        .documents()
        .snapshot(document)
        .unwrap()
        .revision;
    let start = COLOR_TEXT.find(COLOR).unwrap();
    fixture.presentation.options.color_decorations = Some(ColorDecorations {
        document,
        layer: Arc::new(DecorationLayer::new(
            revision,
            0,
            vec![Decoration {
                bytes: start..start + COLOR.len(),
                kind: DecorationKind::Inline(InlineStyle {
                    background: Some(RED),
                    ..Default::default()
                }),
                stickiness: Stickiness::AlwaysGrowsWhenTypingAtEdges,
            }],
        )),
    });
    fixture.frame(Vec::new());
    let swatches = fixture.geometry().color_swatches();
    assert_eq!(swatches.len(), 1);
    let (_, _, swatch) = swatches[0];
    assert_eq!(fixture.hover(swatch.center()), CursorIcon::PointingHand);
    assert_eq!(
        fixture.hover(pos2(swatch.left() - SWATCH_MARGIN_INSET, swatch.center().y)),
        CursorIcon::Text
    );
    assert_eq!(fixture.hover(fixture.point(start + 1)), CursorIcon::Text);
    assert_eq!(fixture.hover(fixture.point(0)), CursorIcon::Text);
}
