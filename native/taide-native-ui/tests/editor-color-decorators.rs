#![cfg(feature = "native-host")]

use std::sync::Arc;

use egui::epaint::{ClippedShape, Shape};
use egui::{Color32, Context, Event, FontId, RawInput, Rect, Vec2, pos2, vec2};
use taide_model::file::{EditorConfigOptions, FileSizeTier, OpenedFile};
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::decoration::{
    Decoration, DecorationKind, DecorationLayer, InlineStyle, Stickiness,
};
use taide_native_editor::document::{DocumentId, Edit, UndoGroup};
use taide_native_editor::store::{EditorLimits, EditorStore, Transaction};
use taide_native_editor::view::{ViewId, ViewKey};
use taide_native_ui::editor_color_decorators::ColorDecorations;
use taide_native_ui::editor_geometry::EditorGeometry;
use taide_native_ui::editor_surface::{
    CursorBlinking, CursorStyle, EditorAppearance, EditorDisplayOptions, EditorPresentation,
    EditorRequest, NativeEditor,
};

const SCREEN: Vec2 = vec2(400.0, 120.0);
const LINE_HEIGHT: f32 = 20.0;
const FONT_SIZE: f32 = 14.0;
const BYTE_LIMIT: usize = 1024 * 1024;
const HISTORY_LIMIT: usize = 8;
const TEXT: &str = "a #ff0000 b";
const COLOR: std::ops::Range<usize> = 2..9;
const RED: [u8; 4] = [255, 0, 0, 255];
const SWATCH_EM: f32 = 0.8;
const ADVANCE_EM: f32 = 1.2;
const EPSILON: f32 = 0.01;
const PIXEL_TOLERANCE: f32 = 1.0;
const DARK_BORDER: Color32 = Color32::from_rgb(0xee, 0xee, 0xee);
const LIGHT_BORDER: Color32 = Color32::BLACK;
const INSERTED: &str = "xx ";
const UNKNOWN_REVISION: u64 = 99;

fn fixture() -> (Context, NativeEditor, EditorStore, ViewId, DocumentId) {
    fixture_with(TEXT)
}

fn fixture_with(text: &str) -> (Context, NativeEditor, EditorStore, ViewId, DocumentId) {
    let mut store = EditorStore::new(EditorLimits {
        max_documents: 1,
        max_views: 1,
        max_undo_groups: HISTORY_LIMIT,
        max_document_bytes: BYTE_LIMIT,
    })
    .unwrap();
    let document = store
        .open_file(
            "/synthetic/colors.css".into(),
            OpenedFile {
                path: "/synthetic/colors.css".into(),
                content: text.into(),
                language_id: "css".into(),
                byte_size: text.len().try_into().unwrap(),
                line_count: 1,
                tier: FileSizeTier::Normal,
                read_only: false,
                encoding_lossy: false,
                modified_ms: 1.0,
                editor_config: EditorConfigOptions::default(),
            },
        )
        .unwrap();
    let view = store
        .attach_view(
            ViewKey {
                window: "color-test".into(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            document,
        )
        .unwrap();
    let editor = NativeEditor {
        appearance: EditorAppearance {
            font: FontId::monospace(FONT_SIZE),
            line_height: LINE_HEIGHT,
            horizontal_padding: 8.0,
            background: Color32::BLACK,
            foreground: Color32::WHITE,
            muted: Color32::GRAY,
            selection: Color32::BLUE,
            cursor: Color32::WHITE,
            current_line: Color32::DARK_GRAY,
            line_numbers: false,
            indent: "    ".into(),
        },
    };
    (Context::default(), editor, store, view, document)
}

fn presentation(decorations: Option<ColorDecorations>) -> EditorPresentation {
    EditorPresentation {
        options: EditorDisplayOptions {
            cursor_style: CursorStyle::Line,
            cursor_blinking: CursorBlinking::Solid,
            color_decorations: decorations,
            ..Default::default()
        },
    }
}

fn decorations(document: DocumentId, revision: u64) -> ColorDecorations {
    decorations_at(document, revision, &[COLOR])
}

fn decorations_at(
    document: DocumentId,
    revision: u64,
    colors: &[std::ops::Range<usize>],
) -> ColorDecorations {
    ColorDecorations {
        document,
        layer: Arc::new(DecorationLayer::new(
            revision,
            0,
            colors
                .iter()
                .map(|bytes| Decoration {
                    bytes: bytes.clone(),
                    kind: DecorationKind::Inline(InlineStyle {
                        background: Some(RED),
                        ..Default::default()
                    }),
                    stickiness: Stickiness::AlwaysGrowsWhenTypingAtEdges,
                })
                .collect(),
        )),
    }
}

fn show(
    context: &Context,
    editor: &NativeEditor,
    store: &mut EditorStore,
    view: ViewId,
    presentation: &EditorPresentation,
) -> (Vec<ClippedShape>, EditorGeometry) {
    let mut geometry = None;
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), SCREEN)),
            events: vec![Event::PointerMoved(pos2(100.0, 50.0))],
            ..Default::default()
        },
        |ui| {
            let shown = editor
                .show_request(
                    ui,
                    store,
                    view,
                    EditorRequest {
                        request_focus: true,
                        keymap: |_: &egui::Ui, _: &Event, _: bool| false,
                        route: |response: &egui::Response| {
                            response.ctx.keyboard_input_route(response.id)
                        },
                        presentation,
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
                )
                .unwrap();
            assert!(shown.errors.is_empty());
            geometry = Some(shown.geometry);
        },
    );
    output.textures_delta.clear();
    (output.shapes, geometry.unwrap())
}

fn flat(shapes: &[ClippedShape]) -> Vec<&Shape> {
    let mut pending = shapes
        .iter()
        .map(|clipped| &clipped.shape)
        .collect::<Vec<_>>();
    let mut result = Vec::new();
    while let Some(shape) = pending.pop() {
        match shape {
            Shape::Vec(shapes) => pending.extend(shapes),
            shape => result.push(shape),
        }
    }
    result
}

fn caret_x(geometry: &EditorGeometry, byte: usize) -> f32 {
    geometry.caret_rect(byte).unwrap().left()
}

#[test]
fn 견본은_색_앞에_0_8em_정사각형으로_그려지고_뒤_글자를_1_2em_민다() {
    let (context, editor, mut store, view, document) = fixture();
    let (_, plain) = show(&context, &editor, &mut store, view, &presentation(None));
    assert!(plain.color_swatches().is_empty());
    let decorated = presentation(Some(decorations(document, 0)));
    show(&context, &editor, &mut store, view, &decorated);
    let (shapes, geometry) = show(&context, &editor, &mut store, view, &decorated);
    let swatches = geometry.color_swatches();
    assert_eq!(swatches.len(), 1);
    let (byte, color, rect) = swatches[0];
    assert_eq!((byte, color), (COLOR.start, RED));
    assert!((rect.width() - SWATCH_EM * FONT_SIZE).abs() < EPSILON);
    assert!((rect.height() - SWATCH_EM * FONT_SIZE).abs() < EPSILON);
    let shifted = (caret_x(&geometry, COLOR.start + 1) - caret_x(&geometry, COLOR.start))
        - (caret_x(&plain, COLOR.start + 1) - caret_x(&plain, COLOR.start));
    assert!(
        (shifted - ADVANCE_EM * FONT_SIZE).abs() < PIXEL_TOLERANCE,
        "{shifted}"
    );
    assert!(rect.left() > caret_x(&geometry, COLOR.start));
    assert!(rect.right() < caret_x(&geometry, COLOR.start + 1));
    let painted = flat(&shapes);
    assert!(painted.iter().any(|shape| matches!(shape,
        Shape::Rect(shape) if shape.fill == Color32::from_rgb(255, 0, 0) && shape.rect == rect)));
    assert!(painted.iter().any(|shape| matches!(shape,
        Shape::Rect(shape) if shape.rect == rect && shape.stroke.color == DARK_BORDER)));
    context.set_theme(egui::Theme::Light);
    show(&context, &editor, &mut store, view, &decorated);
    let (shapes, _) = show(&context, &editor, &mut store, view, &decorated);
    assert!(flat(&shapes).iter().any(|shape| matches!(shape,
        Shape::Rect(shape) if shape.rect == rect && shape.stroke.color == LIGHT_BORDER)));
}

#[test]
fn 이전_revision의_견본은_편집을_따라_옮겨_그리고_추적할_수_없는_견본은_그리지_않는다() {
    let (context, editor, mut store, view, document) = fixture();
    let decorated = presentation(Some(decorations(document, 0)));
    store
        .apply(
            document,
            Transaction {
                revision: 0,
                edits: vec![Edit {
                    bytes: 0..0,
                    text: INSERTED.into(),
                }],
                group: UndoGroup(0),
                origin: None,
                selection_after: None,
            },
        )
        .unwrap();
    show(&context, &editor, &mut store, view, &decorated);
    let (_, geometry) = show(&context, &editor, &mut store, view, &decorated);
    assert_eq!(
        geometry
            .color_swatches()
            .iter()
            .map(|(byte, color, _)| (*byte, *color))
            .collect::<Vec<_>>(),
        [(COLOR.start + INSERTED.len(), RED)]
    );
    let untracked = presentation(Some(decorations(document, UNKNOWN_REVISION)));
    let (_, geometry) = show(&context, &editor, &mut store, view, &untracked);
    assert!(geometry.color_swatches().is_empty());
}

fn glyphs(shapes: &[ClippedShape]) -> Vec<(char, std::ops::Range<f32>)> {
    flat(shapes)
        .into_iter()
        .filter_map(|shape| match shape {
            Shape::Text(text) if text.galley.job.text.contains('#') => Some(text),
            _ => None,
        })
        .flat_map(|text| {
            text.galley.rows.iter().flat_map(|row| {
                let left = text.pos.x + row.pos.x;
                row.glyphs.iter().map(move |glyph| {
                    let start = left + glyph.pos.x;
                    (glyph.chr, start..start + glyph.advance_width)
                })
            })
        })
        .collect()
}

#[test]
fn 견본은_줄_처음과_가운데와_이어진_색에서_모두_앞_글자와_색_글자_사이의_빈자리에_놓인다() {
    const MARGIN_EM: f32 = 0.2;
    const FIRST: std::ops::Range<usize> = 0..7;
    for (text, colors) in [
        (TEXT, vec![COLOR]),
        ("#ff0000 b", vec![FIRST]),
        ("#ff0000#00ff00", vec![FIRST, 7..14]),
    ] {
        let (context, editor, mut store, view, document) = fixture_with(text);
        let decorated = presentation(Some(decorations_at(document, 0, &colors)));
        show(&context, &editor, &mut store, view, &decorated);
        let (shapes, geometry) = show(&context, &editor, &mut store, view, &decorated);
        let glyphs = glyphs(&shapes);
        let hashes = glyphs
            .iter()
            .enumerate()
            .filter(|(_, (character, _))| *character == '#')
            .map(|(index, _)| index)
            .collect::<Vec<_>>();
        let swatches = geometry.color_swatches();
        assert_eq!(swatches.len(), colors.len());
        assert_eq!(hashes.len(), colors.len());
        let line = geometry.caret_rect(0).unwrap();
        for ((bytes, (byte, _, swatch)), hash) in colors.iter().zip(swatches).zip(hashes) {
            assert_eq!(byte, bytes.start);
            let before = hash
                .checked_sub(2)
                .map_or(line.left(), |previous| glyphs[previous].1.end);
            let color = glyphs[hash].1.clone();
            assert!(
                (swatch.left() - before - MARGIN_EM * FONT_SIZE).abs() <= PIXEL_TOLERANCE,
                "{text}: {swatch:?} is not right after {before}"
            );
            assert!(
                (color.start - swatch.right() - MARGIN_EM * FONT_SIZE).abs() <= PIXEL_TOLERANCE,
                "{text}: {swatch:?} touches {color:?}"
            );
            assert!((caret_x(&geometry, bytes.start) - before).abs() <= PIXEL_TOLERANCE);
            assert!((caret_x(&geometry, bytes.start + 1) - color.end).abs() <= PIXEL_TOLERANCE);
            let right_half = color.end - 1.0;
            assert_eq!(
                geometry.byte_at(pos2(right_half, line.center().y)),
                Some(bytes.start + 1)
            );
            assert_eq!(
                geometry.byte_at(pos2(color.start + 1.0, line.center().y)),
                Some(bytes.start)
            );
            let selected = geometry.range_rects(bytes.clone())[0];
            assert!((selected.left() - before).abs() <= PIXEL_TOLERANCE);
            let last = glyphs[hash + bytes.len() - 1].1.end;
            assert!((selected.right() - last).abs() <= PIXEL_TOLERANCE);
        }
    }
}
