#![cfg(all(feature = "native-host", feature = "inspection"))]

use std::collections::HashMap;
use std::ops::Range;
use std::sync::Arc;

use egui::{
    Color32, Context, Event, FontFamily, FontId, Id, Key, Modifiers, RawInput, Rect, Ui, Vec2,
    pos2, vec2,
};
use serde_json::json;
use taide_model::ids::{PaneId, TabId};
use taide_native_editor::document::{DocumentId, EditorError};
use taide_native_editor::documentation::{
    Block, Command, Inline, Kind, RichDocument, SignatureCommand, SignatureTriggers, Signatures,
    Span,
};
use taide_native_editor::store::{EditorLimits, EditorStore};
use taide_native_editor::view::{ViewId, ViewKey};
use taide_native_ui::editor_documentation::{Colors, Content, Part, Provider, Widget};
use taide_native_ui::editor_geometry::EditorGeometry;
use taide_native_ui::editor_surface::{
    EditorAppearance, EditorOutput, EditorPresentation, EditorRequest, NativeEditor,
};

const SCREEN: Vec2 = vec2(800.0, 600.0);
const FONT_SIZE: f32 = 14.0;
const LINE_HEIGHT: f32 = 20.0;
const BYTE_LIMIT: usize = 4096;
const TEXT: &str = "first\nmethod(x,\nend";
const SASH_HOVER: Color32 = Color32::from_rgb(12, 34, 56);
const SASH_SIZE: f32 = 4.0;

#[derive(Default)]
struct Documentation {
    widgets: HashMap<(ViewId, Kind), Widget>,
    requests: Vec<(ViewId, Kind, usize, bool)>,
    closed: Vec<(ViewId, Kind)>,
    links: Vec<String>,
    generation: u64,
    pending: bool,
    image: Option<egui::TextureHandle>,
    image_rect: Option<Rect>,
    image_ids: Vec<Id>,
}

fn rich(text: &str) -> Arc<RichDocument> {
    Arc::new(RichDocument {
        blocks: vec![Block::Paragraph(vec![Inline::Text(Span {
            text: text.into(),
            ..Default::default()
        })])],
    })
}

impl Provider for Documentation {
    fn available(&self, _: &EditorStore, _: ViewId, _: Kind) -> bool {
        true
    }
    fn version(&self, _: &EditorStore, _: ViewId) -> String {
        self.generation.to_string()
    }
    fn triggers(&self, _: &EditorStore, _: ViewId) -> SignatureTriggers {
        let options = serde_json::from_value(
            json!({ "triggerCharacters": ["(", ","], "retriggerCharacters": [")"] }),
        )
        .unwrap();
        SignatureTriggers::from_options([&options])
    }
    fn word(&self, store: &EditorStore, view: ViewId, byte: usize) -> Option<Range<usize>> {
        let document = store
            .documents()
            .snapshot(store.views().get(view)?.document)
            .ok()?;
        let line = taide_native_editor::editing::line_content_range(
            &document,
            document.rope.byte_to_line(byte),
        );
        let text = document.rope.byte_slice(line.clone()).to_string();
        let start = text[..byte - line.start]
            .char_indices()
            .rev()
            .find(|(_, character)| !character.is_alphanumeric())
            .map_or(0, |(index, character)| index + character.len_utf8());
        let end = text[byte - line.start..]
            .char_indices()
            .find(|(_, character)| !character.is_alphanumeric())
            .map_or(text.len(), |(index, _)| index + byte - line.start);
        Some(line.start + start..line.start + end)
    }
    fn request(
        &mut self,
        store: &EditorStore,
        view: ViewId,
        kind: Kind,
        byte: usize,
        keyboard: bool,
    ) -> Result<bool, EditorError> {
        self.requests.push((view, kind, byte, keyboard));
        let content = if self.pending {
            None
        } else {
            Some(match kind {
                Kind::Hover => Content::Hover(vec![Part { range: self.word(store, view, byte).unwrap(), documents: vec![rich("hover documentation")] }]),
                Kind::Signature => Content::Signature {
                    model: Arc::new(Signatures::new(serde_json::from_value(json!({
                        "signatures": [
                            { "label": "f(x)", "activeParameter": 0, "parameters": [{ "label": "x" }] },
                            { "label": "other(x)", "activeParameter": 0 }
                        ], "activeSignature": 0, "activeParameter": 0
                    })).unwrap()).unwrap()), parameter: Some(rich("parameter docs")), documentation: Some(rich("signature docs")),
                },
            })
        };
        self.widgets.insert(
            (view, kind),
            Widget {
                token: self.requests.len().to_string(),
                byte,
                keyboard,
                pending: self.pending,
                content,
            },
        );
        Ok(true)
    }
    fn current(&self, _: &EditorStore, view: ViewId, kind: Kind) -> Option<Widget> {
        self.widgets.get(&(view, kind)).cloned()
    }
    fn close(&mut self, view: ViewId, kind: Kind) {
        self.closed.push((view, kind));
        self.widgets.remove(&(view, kind));
    }
    fn cycle(&mut self, _: &EditorStore, view: ViewId, forward: bool) -> bool {
        let Some(Content::Signature { model, .. }) = self
            .widgets
            .get_mut(&(view, Kind::Signature))
            .and_then(|widget| widget.content.as_mut())
        else {
            return false;
        };
        Arc::make_mut(model).next(forward, true)
    }
    fn open_link(&mut self, _: &Ui, target: &str) -> bool {
        self.links.push(target.into());
        true
    }
    fn image(
        &mut self,
        ui: &mut Ui,
        _: &str,
        alt: &str,
        dimensions: taide_native_editor::documentation::ImageDimensions,
    ) -> Option<egui::Response> {
        let texture = self.image.as_ref()?;
        let size = vec2(
            dimensions.width.unwrap_or_default() as f32,
            dimensions.height.unwrap_or_default() as f32,
        );
        let response = ui.add(
            egui::Image::new(texture)
                .fit_to_exact_size(size)
                .maintain_aspect_ratio(false)
                .alt_text(alt)
                .sense(egui::Sense::click()),
        );
        self.image_rect = Some(response.rect);
        self.image_ids.push(response.id);
        Some(response)
    }
}

#[test]
fn 표시한_문서_이미지의_링크는_클릭과_본문_포커스를_보존한다() {
    let mut fixture = Fixture::new();
    fixture.frame(0.0, Vec::new(), &[]);
    fixture.frame(0.1, Vec::new(), &[Command::ShowHover]);
    fixture.documentation.image = Some(fixture.context.load_texture(
        "synthetic-doc-image",
        egui::ColorImage::filled([2, 1], Color32::WHITE),
        egui::TextureOptions::LINEAR,
    ));
    let target = "file:///synthetic/source.rs#L2,5";
    fixture
        .documentation
        .widgets
        .get_mut(&(fixture.view, Kind::Hover))
        .unwrap()
        .content = Some(Content::Hover(vec![Part {
        range: 0..5,
        documents: vec![Arc::new(RichDocument {
            blocks: vec![Block::Paragraph(vec![Inline::Image {
                source: "synthetic://image".into(),
                alt: "diagram".into(),
                title: "image title".into(),
                link: Some(taide_native_editor::documentation::Link {
                    target: target.into(),
                    title: String::new(),
                }),
                dimensions: taide_native_editor::documentation::ImageDimensions {
                    width: Some(40),
                    height: Some(20),
                },
            }])],
        })],
    }]));
    let second_target = "file:///synthetic/second.rs#L3,1";
    let Some(Content::Hover(parts)) = fixture
        .documentation
        .widgets
        .get_mut(&(fixture.view, Kind::Hover))
        .unwrap()
        .content
        .as_mut()
    else {
        panic!()
    };
    let mut second = parts[0].documents[0].as_ref().clone();
    let Block::Paragraph(inlines) = &mut second.blocks[0] else {
        panic!()
    };
    let Inline::Image {
        link: Some(link), ..
    } = &mut inlines[0]
    else {
        panic!()
    };
    link.target = second_target.into();
    parts[0].documents.push(Arc::new(second));
    fixture.frame(0.2, Vec::new(), &[]);
    fixture.frame(0.3, Vec::new(), &[]);
    let rect = fixture.documentation.image_rect.unwrap();
    assert_eq!(rect.size(), vec2(40.0, 20.0));
    let ids = fixture
        .documentation
        .image_ids
        .iter()
        .rev()
        .take(2)
        .copied()
        .collect::<Vec<_>>();
    assert_ne!(ids[0], ids[1]);
    fixture.frame(
        0.4,
        vec![
            Event::PointerMoved(rect.center()),
            Event::PointerButton {
                pos: rect.center(),
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
        &[],
    );
    fixture.frame(
        0.5,
        vec![Event::PointerButton {
            pos: rect.center(),
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
        &[],
    );
    assert_eq!(fixture.documentation.links, [second_target]);
    assert!(
        fixture
            .context
            .memory(|memory| memory.has_focus(fixture.body.unwrap()))
    );
    assert_eq!(fixture.text(), TEXT);
}

#[test]
fn 짧은_호버는_내용보다_큰_너비와_높이로_늘어나지않는다() {
    let mut fixture = Fixture::new();
    fixture.frame(0.0, Vec::new(), &[]);
    fixture.frame(0.1, Vec::new(), &[Command::ShowHover]);
    fixture.frame(0.2, Vec::new(), &[]);
    fixture.frame(0.3, Vec::new(), &[]);
    let before = fixture.popup(Kind::Hover).unwrap();
    let start = pos2(before.right(), before.center().y);
    fixture.frame(
        0.4,
        vec![
            Event::PointerMoved(start),
            Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
        &[],
    );
    let end = start + vec2(100.0, 0.0);
    fixture.frame(0.5, vec![Event::PointerMoved(end)], &[]);
    fixture.frame(
        0.6,
        vec![Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
        &[],
    );
    fixture.frame(0.7, Vec::new(), &[]);
    let after = fixture.popup(Kind::Hover).unwrap();
    assert!(
        after.width() <= before.width() + 1.0,
        "before={before:?}, after={after:?}"
    );
    let start = pos2(after.center().x, after.bottom());
    let end = start + vec2(0.0, 100.0);
    fixture.frame(
        0.8,
        vec![
            Event::PointerMoved(start),
            Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
        &[],
    );
    fixture.frame(0.9, vec![Event::PointerMoved(end)], &[]);
    fixture.frame(
        1.0,
        vec![Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
        &[],
    );
    fixture.frame(1.1, Vec::new(), &[]);
    assert!(fixture.popup(Kind::Hover).unwrap().height() <= before.height() + 1.0);
}

#[test]
fn 읽기전용_문서의_도움말은_편집을_허용하지않고_같은_모델의_다른_뷰와_분리된다() {
    let mut fixture = Fixture::new();
    let document = fixture
        .store
        .open_file(
            std::path::PathBuf::from("/synthetic/readonly.rs"),
            taide_model::file::OpenedFile {
                path: "/synthetic/readonly.rs".into(),
                content: TEXT.into(),
                language_id: "rust".into(),
                byte_size: u32::try_from(TEXT.len()).unwrap(),
                line_count: 3,
                tier: taide_model::file::FileSizeTier::Normal,
                read_only: true,
                encoding_lossy: false,
                modified_ms: 0.0,
                editor_config: Default::default(),
            },
        )
        .unwrap();
    let first = fixture
        .store
        .attach_view(
            ViewKey {
                window: "readonly".into(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            document,
        )
        .unwrap();
    let second = fixture
        .store
        .attach_view(
            ViewKey {
                window: "readonly".into(),
                pane: PaneId::new(),
                tab: TabId::new(),
            },
            document,
        )
        .unwrap();
    fixture.document = document;
    fixture.view = first;
    fixture.frame(0.0, Vec::new(), &[]);
    fixture.frame(0.1, Vec::new(), &[Command::ShowHover]);
    fixture.frame(0.2, Vec::new(), &[]);
    fixture.frame(0.3, Vec::new(), &[]);
    assert!(fixture.popup(Kind::Hover).is_some());
    let blocked = fixture.frame(0.4, vec![Event::Text("blocked".into())], &[]);
    assert!(blocked.read_only_attempt);
    assert_eq!(fixture.text(), TEXT);
    assert_eq!(
        fixture
            .store
            .documents()
            .snapshot(document)
            .unwrap()
            .revision,
        0
    );
    fixture.view = second;
    fixture.body = None;
    fixture.frame(0.5, Vec::new(), &[]);
    assert!(fixture.popup(Kind::Hover).is_none());
    fixture.frame(
        0.6,
        Vec::new(),
        &[
            Command::ShowHover,
            Command::Signature(SignatureCommand::Trigger),
        ],
    );
    fixture.frame(0.7, Vec::new(), &[]);
    fixture.frame(0.8, Vec::new(), &[]);
    assert!(fixture.popup(Kind::Hover).is_some());
    assert!(fixture.popup(Kind::Signature).is_some());
    assert!(
        fixture
            .documentation
            .requests
            .iter()
            .any(|(view, kind, _, _)| *view == first && *kind == Kind::Hover)
    );
    assert!(
        fixture
            .documentation
            .requests
            .iter()
            .any(|(view, kind, _, _)| *view == second && *kind == Kind::Signature)
    );
    assert_eq!(fixture.text(), TEXT);
    assert!(!fixture.store.documents().snapshot(document).unwrap().dirty);
}

struct Fixture {
    context: Context,
    store: EditorStore,
    document: DocumentId,
    view: ViewId,
    editor: NativeEditor,
    documentation: Documentation,
    geometry: Option<EditorGeometry>,
    body: Option<Id>,
    popups: taide_native_ui::editor_documentation::Geometry,
    painted: Vec<String>,
    painted_rects: Vec<(String, Rect)>,
    sash_fills: Vec<Rect>,
    cursor: egui::CursorIcon,
}

impl Fixture {
    fn new() -> Self {
        Self::with_text(TEXT)
    }

    fn with_text(text: &str) -> Self {
        let context = Context::default();
        context.set_os(egui::os::OperatingSystem::Mac);
        let mut fonts = egui::FontDefinitions::default();
        fonts.families.insert(
            FontFamily::Name(taide_native_ui::font_families::EDITOR_BOLD_FAMILY.into()),
            fonts.families[&FontFamily::Monospace].clone(),
        );
        context.set_fonts(fonts);
        let mut store = EditorStore::new(EditorLimits {
            max_documents: 4,
            max_views: 4,
            max_undo_groups: 4,
            max_document_bytes: BYTE_LIMIT,
        })
        .unwrap();
        let document = store
            .open_untitled(TabId::new(), text, "rust".into())
            .unwrap();
        let view = store
            .attach_view(
                ViewKey {
                    window: "fixture".into(),
                    pane: PaneId::new(),
                    tab: TabId::new(),
                },
                document,
            )
            .unwrap();
        Self {
            context,
            store,
            document,
            view,
            editor: NativeEditor {
                appearance: EditorAppearance {
                    font: FontId::monospace(FONT_SIZE),
                    line_height: LINE_HEIGHT,
                    horizontal_padding: 0.0,
                    background: Color32::BLACK,
                    foreground: Color32::WHITE,
                    muted: Color32::GRAY,
                    selection: Color32::BLUE,
                    cursor: Color32::WHITE,
                    current_line: Color32::TRANSPARENT,
                    line_numbers: false,
                    indent: "    ".into(),
                },
            },
            documentation: Documentation::default(),
            geometry: None,
            body: None,
            popups: Default::default(),
            painted: Vec::new(),
            painted_rects: Vec::new(),
            sash_fills: Vec::new(),
            cursor: egui::CursorIcon::Default,
        }
    }

    fn frame(&mut self, time: f64, events: Vec<Event>, commands: &[Command]) -> EditorOutput {
        self.frame_expect_errors(time, events, commands, &[])
    }

    fn frame_expect_errors(
        &mut self,
        time: f64,
        events: Vec<Event>,
        commands: &[Command],
        expected: &[EditorError],
    ) -> EditorOutput {
        let mut rendered = None;
        let mut presentation = EditorPresentation::default();
        presentation.options.documentation_colors = Some(Colors {
            background: Color32::DARK_GRAY,
            foreground: Color32::WHITE,
            border: Color32::GRAY,
            highlight: Color32::YELLOW,
            link: Color32::LIGHT_BLUE,
            code_background: Color32::BLACK,
            shadow: Color32::BLACK,
        });
        presentation.options.sash_hover = Some(SASH_HOVER);
        let initial = self.body.is_none();
        let mut output = self.context.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(pos2(0.0, 0.0), SCREEN)),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ui| {
                rendered = Some(
                    self.editor
                        .show_request(
                            ui,
                            &mut self.store,
                            self.view,
                            EditorRequest {
                                request_focus: initial,
                                keymap: |_: &Ui, _: &Event, _: bool| false,
                                route: |response: &egui::Response| {
                                    response.ctx.keyboard_input_route(response.id)
                                },
                                presentation: &presentation,
                                tokens: |_: &EditorStore| None,
                                language: None,
                                decorations: &[],
                                fold_commands: &[],
                                fold_controls: None,
                                problems: None,
                                locations: None,
                                syntax_folds: None,
                                documentation: Some(&mut self.documentation),
                                documentation_commands: commands,
                                #[cfg(feature = "native-host")]
                                completion: None,
                                #[cfg(feature = "native-host")]
                                completion_commands: &[],
                            },
                        )
                        .unwrap(),
                );
            },
        );
        self.painted = output
            .shapes
            .iter()
            .filter_map(|shape| {
                if let egui::Shape::Text(text) = &shape.shape {
                    Some(text.galley.job.text.clone())
                } else {
                    None
                }
            })
            .collect();
        self.painted_rects = output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Text(text) => Some((
                    text.galley.job.text.clone(),
                    Rect::from_min_size(text.pos, text.galley.size()),
                )),
                _ => None,
            })
            .collect();
        self.sash_fills = output
            .shapes
            .iter()
            .filter_map(|shape| match &shape.shape {
                egui::Shape::Rect(rect) if rect.fill == SASH_HOVER => Some(rect.rect),
                _ => None,
            })
            .collect();
        self.cursor = output.platform_output.cursor_icon;
        output.textures_delta.clear();
        let rendered = rendered.unwrap();
        assert_eq!(rendered.errors, expected);
        self.geometry = Some(rendered.geometry.clone());
        self.body = Some(rendered.response.id);
        self.popups = rendered.documentation_geometry;
        rendered
    }

    fn text(&self) -> String {
        self.store
            .documents()
            .snapshot(self.document)
            .unwrap()
            .rope
            .to_string()
    }
    fn open_long_hover(&mut self, line: usize) -> Rect {
        self.open_hover(0.0, line, &"long documentation ".repeat(40))
    }

    fn open_hover(&mut self, time: f64, line: usize, text: &str) -> Rect {
        let head = self
            .store
            .documents()
            .snapshot(self.document)
            .unwrap()
            .rope
            .line_to_byte(line);
        let current = self.store.views().get(self.view).unwrap().clone();
        self.store
            .set_view_state(
                self.view,
                taide_native_editor::view::SelectionSet {
                    primary: 0,
                    selections: vec![taide_native_editor::view::Selection { anchor: head, head }],
                },
                current.scroll,
                current.folds,
            )
            .unwrap();
        self.frame(time, Vec::new(), &[]);
        self.frame(time + 0.1, Vec::new(), &[Command::ShowHover]);
        self.answer_hover(text);
        self.frame(time + 0.2, Vec::new(), &[]);
        self.frame(time + 0.3, Vec::new(), &[]);
        self.popup(Kind::Hover).unwrap()
    }

    fn answer_hover(&mut self, text: &str) {
        let widget = self
            .documentation
            .widgets
            .get_mut(&(self.view, Kind::Hover))
            .unwrap();
        widget.pending = false;
        widget.content = Some(Content::Hover(vec![Part {
            range: widget.byte..widget.byte,
            documents: vec![rich(text)],
        }]));
    }

    fn drag(&mut self, time: f64, start: egui::Pos2, end: egui::Pos2) {
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        self.frame(time, vec![Event::PointerMoved(start)], &[]);
        self.frame(time + 0.1, vec![button(start, true)], &[]);
        self.frame(time + 0.2, vec![Event::PointerMoved(end)], &[]);
        self.frame(time + 0.3, vec![button(end, false)], &[]);
        self.frame(time + 0.4, Vec::new(), &[]);
    }

    fn popup(&self, kind: Kind) -> Option<Rect> {
        match kind {
            Kind::Hover => self.popups.hover,
            Kind::Signature => self.popups.signature,
        }
    }
}

fn is_same_rect(left: Rect, right: Rect) -> bool {
    const PIXEL: f32 = 1.0;
    (left.min - right.min).length() <= PIXEL && (left.max - right.max).length() <= PIXEL
}

fn key(key: Key, modifiers: Modifiers) -> Event {
    Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers,
    }
}

#[test]
fn 포인터_호버는_원본_지연과_sticky_숨김을_따르고_본문을_편집하지않는다() {
    let mut fixture = Fixture::new();
    fixture.frame(0.0, Vec::new(), &[]);
    let point = fixture
        .geometry
        .as_ref()
        .unwrap()
        .caret_rect("first\nme".len())
        .unwrap()
        .center()
        + vec2(1.0, 0.0);
    fixture.frame(0.05, vec![Event::PointerMoved(point)], &[]);
    fixture.frame(0.19, Vec::new(), &[]);
    assert!(fixture.documentation.requests.is_empty());
    fixture.frame(0.21, Vec::new(), &[]);
    assert_eq!(fixture.documentation.requests.len(), 1);
    assert!(fixture.popup(Kind::Hover).is_none());
    fixture.frame(0.36, Vec::new(), &[]);
    fixture.frame(0.37, Vec::new(), &[]);
    let popup = fixture.popup(Kind::Hover).unwrap();
    fixture.frame(0.40, vec![Event::PointerMoved(popup.center())], &[]);
    let moved_popup = fixture.popup(Kind::Hover);
    assert!(
        fixture
            .documentation
            .widgets
            .contains_key(&(fixture.view, Kind::Hover)),
        "before={popup:?}; after={moved_popup:?}; requests={:?}; closed={:?}",
        fixture.documentation.requests,
        fixture.documentation.closed
    );
    fixture.frame(1.0, Vec::new(), &[]);
    assert!(
        fixture
            .documentation
            .widgets
            .contains_key(&(fixture.view, Kind::Hover)),
        "before={popup:?}; moved={moved_popup:?}; after={:?}; requests={:?}; closed={:?}",
        fixture.popup(Kind::Hover),
        fixture.documentation.requests,
        fixture.documentation.closed
    );
    fixture.frame(1.1, vec![Event::PointerGone], &[]);
    fixture.frame(1.35, Vec::new(), &[]);
    assert!(
        fixture
            .documentation
            .widgets
            .contains_key(&(fixture.view, Kind::Hover))
    );
    fixture.frame(1.42, Vec::new(), &[]);
    assert!(
        !fixture
            .documentation
            .widgets
            .contains_key(&(fixture.view, Kind::Hover))
    );
    assert_eq!(fixture.text(), TEXT);
}

#[test]
fn 명시_호버의_두번째_실행은_focus하고_escape_뒤_같은_frame_문자를_본문에_전달한다() {
    let mut fixture = Fixture::new();
    fixture.frame(0.0, Vec::new(), &[]);
    fixture.frame(0.1, Vec::new(), &[Command::ShowHover]);
    fixture.frame(0.2, Vec::new(), &[]);
    assert!(fixture.popup(Kind::Hover).is_some());
    fixture.frame(0.3, Vec::new(), &[Command::ShowHover]);
    let popup_id = fixture.body.unwrap().with("documentation-hover");
    assert!(fixture.context.memory(|memory| memory.has_focus(popup_id)));
    assert_eq!(fixture.documentation.requests.len(), 1);
    fixture.frame(
        0.4,
        vec![key(Key::Escape, Modifiers::NONE), Event::Text("Q".into())],
        &[],
    );
    assert_eq!(fixture.text(), format!("Q{TEXT}"));
    assert!(
        !fixture
            .documentation
            .widgets
            .contains_key(&(fixture.view, Kind::Hover))
    );
    assert!(
        fixture
            .context
            .memory(|memory| memory.has_focus(fixture.body.unwrap()))
    );
}

#[test]
fn 자동_시그니처는_trailing_요청과_복수서명_키를_소비하고_다음_문자와_escape를_보존한다() {
    let mut fixture = Fixture::new();
    fixture.frame(0.0, Vec::new(), &[]);
    fixture.frame(0.1, vec![Event::Text("f(".into())], &[]);
    fixture.frame(0.2, Vec::new(), &[]);
    assert!(fixture.documentation.requests.is_empty());
    fixture.frame(0.23, Vec::new(), &[]);
    fixture.frame(0.24, Vec::new(), &[]);
    assert_eq!(fixture.documentation.requests.len(), 1);
    assert_eq!(fixture.documentation.requests[0].1, Kind::Signature);
    assert!(fixture.popup(Kind::Signature).is_some());
    fixture.frame(
        0.3,
        vec![
            key(Key::ArrowDown, Modifiers::NONE),
            Event::Text("x".into()),
        ],
        &[],
    );
    let Some(Content::Signature { model, .. }) = fixture.documentation.widgets
        [&(fixture.view, Kind::Signature)]
        .content
        .as_ref()
    else {
        panic!("expected signature")
    };
    assert_eq!(model.index(), 1);
    assert_eq!(fixture.text(), format!("f(x{TEXT}"));
    fixture.frame(
        0.4,
        vec![key(Key::Escape, Modifiers::SHIFT), Event::Text("Z".into())],
        &[],
    );
    assert!(
        !fixture
            .documentation
            .widgets
            .contains_key(&(fixture.view, Kind::Signature))
    );
    assert_eq!(fixture.text(), format!("f(xZ{TEXT}"));
}

#[test]
fn provider_교체와_본문_선택변경은_문서_호버를_닫는다() {
    let mut fixture = Fixture::new();
    fixture.frame(0.0, Vec::new(), &[]);
    fixture.frame(0.1, Vec::new(), &[Command::ShowHover]);
    fixture.frame(0.2, Vec::new(), &[]);
    assert!(
        fixture
            .documentation
            .widgets
            .contains_key(&(fixture.view, Kind::Hover))
    );
    fixture.documentation.generation += 1;
    fixture.frame(0.3, Vec::new(), &[]);
    assert!(
        !fixture
            .documentation
            .widgets
            .contains_key(&(fixture.view, Kind::Hover))
    );
    fixture.frame(0.4, Vec::new(), &[Command::ShowHover]);
    fixture.frame(0.5, vec![key(Key::ArrowRight, Modifiers::NONE)], &[]);
    assert!(
        !fixture
            .documentation
            .widgets
            .contains_key(&(fixture.view, Kind::Hover))
    );
    assert_eq!(fixture.text(), TEXT);
}

#[test]
fn 보류_호버는_900ms_대기표시를_보이고_부분응답_문서를_함께_유지한다() {
    let mut fixture = Fixture::new();
    fixture.documentation.pending = true;
    fixture.frame(0.0, Vec::new(), &[]);
    let point = fixture
        .geometry
        .as_ref()
        .unwrap()
        .caret_rect("first\nme".len())
        .unwrap()
        .center()
        + vec2(1.0, 0.0);
    fixture.frame(0.05, vec![Event::PointerMoved(point)], &[]);
    fixture.frame(0.21, Vec::new(), &[]);
    fixture.frame(0.94, Vec::new(), &[]);
    assert!(fixture.popup(Kind::Hover).is_none());
    fixture.frame(0.96, Vec::new(), &[]);
    assert!(fixture.popup(Kind::Hover).is_some());
    fixture.frame(0.97, Vec::new(), &[]);
    assert!(fixture.painted.iter().any(|text| text == "Loading..."));
    fixture
        .documentation
        .widgets
        .get_mut(&(fixture.view, Kind::Hover))
        .unwrap()
        .content = Some(Content::Hover(vec![Part {
        range: 6..12,
        documents: vec![rich("partial documentation")],
    }]));
    fixture.frame(1.0, Vec::new(), &[]);
    assert!(
        fixture
            .painted
            .iter()
            .any(|text| text == "partial documentation")
    );
    assert!(fixture.painted.iter().any(|text| text == "Loading..."));
    assert_eq!(fixture.documentation.requests.len(), 1);
}

#[test]
fn 시그니처_다음_버튼은_본문_focus를_보존하고_같은_frame_입력을_막지않는다() {
    let mut fixture = Fixture::new();
    fixture.frame(0.0, Vec::new(), &[]);
    fixture.frame(
        0.1,
        Vec::new(),
        &[Command::Signature(SignatureCommand::Trigger)],
    );
    fixture.frame(0.2, Vec::new(), &[]);
    fixture.frame(0.3, Vec::new(), &[]);
    let next = fixture
        .context
        .read_response(
            fixture
                .body
                .unwrap()
                .with("documentation-signature")
                .with("next"),
        )
        .unwrap()
        .rect
        .center();
    fixture.frame(
        0.4,
        vec![
            Event::PointerMoved(next),
            Event::PointerButton {
                pos: next,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
            Event::PointerButton {
                pos: next,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            },
            Event::Text("Z".into()),
        ],
        &[],
    );
    assert_eq!(fixture.text(), format!("Z{TEXT}"));
    assert!(
        fixture
            .context
            .memory(|memory| memory.has_focus(fixture.body.unwrap()))
    );
    let Some(Content::Signature { model, .. }) = fixture.documentation.widgets
        [&(fixture.view, Kind::Signature)]
        .content
        .as_ref()
    else {
        panic!("expected signature")
    };
    assert_eq!(model.index(), 1);
}

#[test]
fn 호버와_시그니처_본문은_원본_monaco_hover처럼_끌어_선택되지만_커서는_화살표이고_시그니처_이전_다음은_손가락이다()
 {
    let text_rect = |fixture: &Fixture, text: &str| {
        fixture
            .painted_rects
            .iter()
            .find(|(painted, _)| painted == text)
            .map(|(_, rect)| *rect)
            .unwrap_or_else(|| panic!("{text} was not painted"))
    };
    let pointer = |pos, pressed| Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let mut fixture = Fixture::new();
    let mut failures = Vec::new();
    fixture.frame(0.0, Vec::new(), &[]);
    fixture.frame(0.1, Vec::new(), &[Command::ShowHover]);
    fixture.frame(0.2, Vec::new(), &[]);
    fixture.frame(0.3, Vec::new(), &[]);
    let hover_text = text_rect(&fixture, "hover documentation");
    fixture.frame(0.4, vec![Event::PointerMoved(hover_text.center())], &[]);
    fixture.frame(0.5, Vec::new(), &[]);
    if fixture.cursor != egui::CursorIcon::Default {
        failures.push(format!("hover text shows {:?}", fixture.cursor));
    }
    let start = hover_text.left_center();
    let end = hover_text.right_center();
    fixture.frame(
        0.6,
        vec![Event::PointerMoved(start), pointer(start, true)],
        &[],
    );
    fixture.frame(0.7, vec![Event::PointerMoved(end)], &[]);
    if fixture.cursor != egui::CursorIcon::Default {
        failures.push(format!(
            "dragging over hover text shows {:?}",
            fixture.cursor
        ));
    }
    fixture.frame(0.8, vec![pointer(end, false)], &[]);
    if !fixture
        .context
        .plugin::<egui::text_selection::LabelSelectionState>()
        .lock()
        .has_selection()
    {
        failures.push("dragging over hover text did not select it".into());
    }
    if fixture.popup(Kind::Hover).is_none() {
        failures.push("selecting hover text closed the hover".into());
    }
    fixture.frame(
        0.9,
        Vec::new(),
        &[Command::Signature(SignatureCommand::Trigger)],
    );
    fixture.frame(1.0, Vec::new(), &[]);
    fixture.frame(1.1, Vec::new(), &[]);
    let label = text_rect(&fixture, "f(x)");
    fixture.frame(1.2, vec![Event::PointerMoved(label.center())], &[]);
    fixture.frame(1.3, Vec::new(), &[]);
    if fixture.cursor != egui::CursorIcon::Default {
        failures.push(format!("signature label shows {:?}", fixture.cursor));
    }
    let signature = fixture.body.unwrap().with("documentation-signature");
    for (time, button) in [(1.4, "previous"), (1.6, "next")] {
        let center = fixture
            .context
            .read_response(signature.with(button))
            .unwrap()
            .rect
            .center();
        fixture.frame(time, vec![Event::PointerMoved(center)], &[]);
        fixture.frame(time + 0.1, Vec::new(), &[]);
        if fixture.cursor != egui::CursorIcon::PointingHand {
            failures.push(format!(
                "signature {button} button shows {:?}",
                fixture.cursor
            ));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 포커스한_호버의_provider_교체는_본문에_포커스와_같은_frame_문자를_돌려준다() {
    let mut fixture = Fixture::new();
    fixture.frame(0.0, Vec::new(), &[]);
    fixture.frame(0.1, Vec::new(), &[Command::ShowHover]);
    fixture.frame(0.2, Vec::new(), &[]);
    fixture.frame(0.3, Vec::new(), &[Command::ShowHover]);
    assert!(
        fixture
            .context
            .memory(|memory| memory.has_focus(fixture.body.unwrap().with("documentation-hover")))
    );
    fixture.documentation.generation += 1;
    fixture.frame(0.4, vec![Event::Text("Z".into())], &[]);
    assert_eq!(fixture.text(), format!("Z{TEXT}"));
    assert!(
        fixture
            .context
            .memory(|memory| memory.has_focus(fixture.body.unwrap()))
    );
    assert!(fixture.popup(Kind::Hover).is_none());
}

#[test]
fn 호버의_오른쪽_크기조절은_내용과_본문_focus를_유지한다() {
    let mut fixture = Fixture::new();
    fixture.frame(0.0, Vec::new(), &[]);
    fixture.frame(0.1, Vec::new(), &[Command::ShowHover]);
    fixture
        .documentation
        .widgets
        .get_mut(&(fixture.view, Kind::Hover))
        .unwrap()
        .content = Some(Content::Hover(vec![Part {
        range: 0..5,
        documents: vec![rich(&"long documentation ".repeat(40))],
    }]));
    fixture.frame(0.2, Vec::new(), &[]);
    fixture.frame(0.3, Vec::new(), &[]);
    let before = fixture.popup(Kind::Hover).unwrap();
    let start = pos2(before.right(), before.center().y);
    fixture.frame(
        0.4,
        vec![
            Event::PointerMoved(start),
            Event::PointerButton {
                pos: start,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            },
        ],
        &[],
    );
    let end = start - vec2(100.0, 0.0);
    fixture.frame(0.5, vec![Event::PointerMoved(end)], &[]);
    fixture.frame(
        0.6,
        vec![Event::PointerButton {
            pos: end,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: Modifiers::NONE,
        }],
        &[],
    );
    fixture.frame(0.7, Vec::new(), &[]);
    let after = fixture.popup(Kind::Hover).unwrap();
    assert!(
        after.width() < before.width() - 80.0,
        "before={before:?}, after={after:?}"
    );
    assert!(
        fixture
            .context
            .memory(|memory| memory.has_focus(fixture.body.unwrap()))
    );
    assert_eq!(fixture.documentation.requests.len(), 1);
    assert_eq!(fixture.text(), TEXT);
}

#[test]
fn ime_조합_중_명시_도움말은_조합과_본문_입력을_보존한다() {
    let mut fixture = Fixture::new();
    fixture.frame(0.0, Vec::new(), &[]);
    fixture.frame(
        0.1,
        vec![Event::Ime(egui::ImeEvent::Preedit {
            text: "한".into(),
            active_range_chars: None,
        })],
        &[],
    );
    assert!(
        fixture
            .store
            .views()
            .get(fixture.view)
            .unwrap()
            .composition
            .is_some()
    );
    fixture.frame(
        0.2,
        Vec::new(),
        &[
            Command::ShowHover,
            Command::Signature(SignatureCommand::Trigger),
        ],
    );
    assert!(fixture.documentation.requests.is_empty());
    assert!(
        fixture
            .store
            .views()
            .get(fixture.view)
            .unwrap()
            .composition
            .is_some()
    );
    fixture.frame(
        0.3,
        vec![Event::Ime(egui::ImeEvent::Commit("한".into()))],
        &[],
    );
    assert_eq!(fixture.text(), format!("한{TEXT}"));
    assert!(fixture.documentation.requests.is_empty());
}

#[test]
fn 명시_호버는_command_chord의_modifier가_눌려있어도_표시한다() {
    let mut fixture = Fixture::new();
    fixture.frame(0.0, Vec::new(), &[]);
    fixture.frame(
        0.1,
        vec![Event::ModifiersChanged(
            Modifiers::MAC_CMD | Modifiers::COMMAND,
        )],
        &[Command::ShowHover],
    );
    fixture.frame(0.2, Vec::new(), &[]);
    assert!(fixture.popup(Kind::Hover).is_some());
    assert_eq!(fixture.documentation.requests.len(), 1);
    assert_eq!(fixture.text(), TEXT);
}

#[test]
fn hide_hover_명령은_열린_hover만_닫고_닫혀_있으면_무동작이다() {
    let mut fixture = Fixture::new();
    fixture.frame(0.0, Vec::new(), &[]);
    fixture.frame(0.1, Vec::new(), &[Command::HideHover]);
    assert!(fixture.documentation.closed.is_empty());
    fixture.frame(0.2, Vec::new(), &[Command::ShowHover]);
    fixture.frame(0.3, Vec::new(), &[]);
    assert!(fixture.popup(Kind::Hover).is_some());
    fixture.frame(0.4, Vec::new(), &[Command::HideHover]);
    fixture.frame(0.5, Vec::new(), &[]);
    assert!(fixture.popup(Kind::Hover).is_none());
    assert_eq!(
        fixture.documentation.closed,
        vec![(fixture.view, Kind::Hover)]
    );
    assert_eq!(fixture.text(), TEXT);
}

#[test]
fn 호버의_크기조절_가장자리는_monaco_sash처럼_mac에서_col_row_resize_그밖에서_ew_ns_resize를_hover와_끄는_동안_낸다()
 {
    const FRAME_STEP: f64 = 0.1;
    const AWAY: Vec2 = vec2(-60.0, 0.0);
    let mut failures = Vec::new();
    for (os, column, row) in [
        (
            egui::os::OperatingSystem::Mac,
            egui::CursorIcon::ResizeColumn,
            egui::CursorIcon::ResizeRow,
        ),
        (
            egui::os::OperatingSystem::Windows,
            egui::CursorIcon::ResizeHorizontal,
            egui::CursorIcon::ResizeVertical,
        ),
    ] {
        let mut fixture = Fixture::new();
        fixture.context.set_os(os);
        fixture.frame(0.0, Vec::new(), &[]);
        fixture.frame(0.1, Vec::new(), &[Command::ShowHover]);
        fixture
            .documentation
            .widgets
            .get_mut(&(fixture.view, Kind::Hover))
            .unwrap()
            .content = Some(Content::Hover(vec![Part {
            range: 0..5,
            documents: vec![rich(&"long documentation ".repeat(40))],
        }]));
        fixture.frame(0.2, Vec::new(), &[]);
        fixture.frame(0.3, Vec::new(), &[]);
        let popup = fixture.popup(Kind::Hover).unwrap();
        assert!(
            popup.top() >= LINE_HEIGHT - 1.0,
            "{os:?}: the first line hover opens below its line {popup:?}"
        );
        let mut time = 1.0;
        for (name, position, expected) in [
            ("right edge", popup.right_center(), column),
            ("bottom edge", popup.center_bottom(), row),
        ] {
            fixture.frame(time, vec![Event::PointerMoved(position)], &[]);
            fixture.frame(time + FRAME_STEP, Vec::new(), &[]);
            if fixture.cursor != expected {
                failures.push(format!(
                    "{os:?} {name}: {:?}, expected {expected:?}",
                    fixture.cursor
                ));
            }
            time += 1.0;
        }
        let start = popup.right_center();
        fixture.frame(
            time,
            vec![
                Event::PointerMoved(start),
                Event::PointerButton {
                    pos: start,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
            &[],
        );
        fixture.frame(
            time + FRAME_STEP,
            vec![Event::PointerMoved(start + AWAY)],
            &[],
        );
        if fixture.cursor != column {
            failures.push(format!(
                "{os:?} dragging the right edge: {:?}, expected {column:?}",
                fixture.cursor
            ));
        }
        fixture.frame(
            time + FRAME_STEP * 2.0,
            vec![Event::PointerButton {
                pos: start + AWAY,
                button: egui::PointerButton::Primary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
            &[],
        );
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 호버의_모서리_손잡이는_줄_아래와_위_어느_쪽에_떠도_대각선_커서이고_끄는_동안_all_scroll로_가로와_세로를_함께_조절한다()
 {
    const LINES: usize = 20;
    const LOW_LINE: usize = 15;
    const SHRINK: Vec2 = vec2(100.0, 40.0);
    const GROW: Vec2 = vec2(30.0, 20.0);
    const LONG_HOVER_HEIGHT: f32 = 100.0;
    const OUTSIDE: f32 = 3.0;
    const PIXEL: f32 = 1.0;
    const MINIMUM_WIDTH: f32 = 150.0;
    const MINIMUM_HEIGHT_PADDING: f32 = 8.0;
    let mut failures = Vec::new();
    for (name, line, hover) in [
        ("below its line", 0, egui::CursorIcon::ResizeNwSe),
        ("above its line", LOW_LINE, egui::CursorIcon::ResizeNeSw),
    ] {
        let mut fixture = Fixture::with_text(&"method\n".repeat(LINES));
        let before = fixture.open_long_hover(line);
        if before.height() < LONG_HOVER_HEIGHT {
            failures.push(format!("{name}: the grown content is cut to {before:?}"));
        }
        let is_above = before.top() < line as f32 * LINE_HEIGHT;
        assert_eq!(is_above, line == LOW_LINE, "{name}: {before:?}");
        let outward = if is_above { -1.0 } else { 1.0 };
        let corner = |rect: Rect| {
            if is_above {
                rect.right_top()
            } else {
                rect.right_bottom()
            }
        };
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let start = corner(before) + vec2(OUTSIDE, OUTSIDE * outward);
        let end = start - vec2(SHRINK.x, SHRINK.y * outward);
        fixture.frame(1.0, vec![Event::PointerMoved(start)], &[]);
        fixture.frame(1.1, Vec::new(), &[]);
        if fixture.cursor != hover {
            failures.push(format!(
                "{name} corner: {:?}, expected {hover:?}",
                fixture.cursor
            ));
        }
        fixture.frame(1.2, vec![button(start, true)], &[]);
        fixture.frame(1.3, vec![Event::PointerMoved(end)], &[]);
        if fixture.cursor != egui::CursorIcon::AllScroll {
            failures.push(format!(
                "{name} dragging the corner: {:?}, expected AllScroll",
                fixture.cursor
            ));
        }
        fixture.frame(1.4, vec![button(end, false)], &[]);
        fixture.frame(1.5, Vec::new(), &[]);
        let Some(after) = fixture.popup(Kind::Hover) else {
            failures.push(format!("{name}: pressing the corner closed the hover"));
            continue;
        };
        let shrunk = before.size() - after.size() - SHRINK;
        if shrunk.x.abs() > PIXEL || shrunk.y.abs() > PIXEL {
            failures.push(format!("{name}: {before:?} became {after:?}"));
        }
        let fixed = |rect: Rect| if is_above { rect.bottom() } else { rect.top() };
        if (fixed(before) - fixed(after)).abs() > PIXEL {
            failures.push(format!("{name}: the edge at its line moved, {after:?}"));
        }
        fixture.frame(1.6, vec![Event::PointerMoved(corner(after))], &[]);
        fixture.frame(1.7, Vec::new(), &[]);
        if fixture.cursor != hover {
            failures.push(format!(
                "{name} corner after the drag: {:?}, expected {hover:?}",
                fixture.cursor
            ));
        }
        let start = corner(after);
        let grown = start + vec2(GROW.x, GROW.y * outward);
        let far = start - vec2(SCREEN.x, SCREEN.y * outward);
        fixture.frame(1.8, vec![button(start, true)], &[]);
        fixture.frame(1.9, vec![Event::PointerMoved(grown)], &[]);
        fixture.frame(2.0, Vec::new(), &[]);
        let larger = fixture.popup(Kind::Hover).unwrap();
        let growth = larger.size() - after.size() - GROW;
        if growth.x.abs() > PIXEL || growth.y.abs() > PIXEL {
            failures.push(format!("{name}: {after:?} grew to {larger:?}"));
        }
        fixture.frame(2.1, vec![Event::PointerMoved(far)], &[]);
        fixture.frame(2.2, vec![button(far, false)], &[]);
        fixture.frame(2.3, Vec::new(), &[]);
        let least = fixture.popup(Kind::Hover).unwrap();
        let excess = least.size() - vec2(MINIMUM_WIDTH, LINE_HEIGHT + MINIMUM_HEIGHT_PADDING);
        if excess.x.abs() > PIXEL || excess.y.abs() > PIXEL {
            failures.push(format!("{name}: the smallest hover is {least:?}"));
        }
        if (fixed(before) - fixed(least)).abs() > PIXEL {
            failures.push(format!("{name}: the edge at its line moved, {least:?}"));
        }
        assert_eq!(fixture.text(), "method\n".repeat(LINES));
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 호버의_sash는_원본처럼_300ms_머문_뒤와_끄는_동안에만_hover_색이고_모서리에서는_두_변이_함께_물든다()
 {
    const STEP: f64 = 0.1;
    let mut failures = Vec::new();
    for name in ["side", "end", "corner"] {
        let mut fixture = Fixture::new();
        let popup = fixture.open_long_hover(0);
        let edges = |popup: Rect| {
            let side =
                Rect::from_center_size(popup.right_center(), vec2(SASH_SIZE, popup.height()));
            let end = Rect::from_center_size(popup.center_bottom(), vec2(popup.width(), SASH_SIZE));
            match name {
                "side" => vec![side],
                "end" => vec![end],
                _ => vec![side, end],
            }
        };
        let handle = match name {
            "side" => popup.right_center(),
            "end" => popup.center_bottom(),
            _ => popup.right_bottom(),
        };
        let button = |pos, pressed| Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        };
        let mut step = 10;
        let mut frame = |fixture: &mut Fixture, events: Vec<Event>| {
            step += 1;
            fixture.frame(f64::from(step) * STEP, events, &[]);
        };
        let mut expect = |fixture: &Fixture, phase: &str, expected: Vec<Rect>| {
            let near = |left: &Rect, right: &Rect| {
                (left.min - right.min).length() < 1.0 && (left.max - right.max).length() < 1.0
            };
            let fills = &fixture.sash_fills;
            if fills.len() != expected.len()
                || !fills
                    .iter()
                    .zip(&expected)
                    .all(|(left, right)| near(left, right))
            {
                failures.push(format!("{name} {phase}: {fills:?}, expected {expected:?}"));
            }
        };
        frame(&mut fixture, vec![Event::PointerMoved(handle)]);
        frame(&mut fixture, Vec::new());
        frame(&mut fixture, Vec::new());
        expect(&fixture, "200ms after entering", Vec::new());
        for _ in 0..4 {
            frame(&mut fixture, Vec::new());
        }
        expect(&fixture, "hovered", edges(popup));
        frame(&mut fixture, vec![Event::PointerMoved(popup.center())]);
        frame(&mut fixture, Vec::new());
        frame(&mut fixture, Vec::new());
        expect(&fixture, "left", Vec::new());
        frame(&mut fixture, vec![Event::PointerMoved(handle)]);
        frame(&mut fixture, vec![button(handle, true)]);
        frame(&mut fixture, Vec::new());
        expect(&fixture, "pressed for 100ms", edges(popup));
        frame(&mut fixture, vec![Event::PointerMoved(popup.min)]);
        frame(&mut fixture, Vec::new());
        frame(&mut fixture, Vec::new());
        let resized = fixture.popup(Kind::Hover).unwrap();
        expect(&fixture, "dragged past its limit", edges(resized));
        frame(&mut fixture, vec![button(popup.min, false)]);
        frame(
            &mut fixture,
            vec![Event::PointerMoved(popup.min - vec2(0.0, 10.0))],
        );
        frame(&mut fixture, Vec::new());
        frame(&mut fixture, Vec::new());
        expect(&fixture, "released away from it", Vec::new());
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 크기를_바꾼_호버를_닫고_다시_열면_원본처럼_내용에_맞는_크기로_열린다() {
    const LINES: usize = 20;
    const LOW_LINE: usize = 15;
    const MINIMUM_HEIGHT: f32 = 100.0;
    const PIXEL: f32 = 1.0;
    let long = "long documentation ".repeat(40);
    let mut failures = Vec::new();
    for line in [0, LOW_LINE] {
        let corner = |rect: Rect| {
            if line == LOW_LINE {
                rect.right_top()
            } else {
                rect.right_bottom()
            }
        };
        let mut check = |name: &str, natural: Rect, reopened: Rect| {
            if !is_same_rect(natural, reopened) {
                failures.push(format!("line {line} {name}: {reopened:?}, not {natural:?}"));
            }
        };
        let natural = Fixture::with_text(&"method\n".repeat(LINES)).open_hover(0.0, line, &long);
        assert!(natural.height() > MINIMUM_HEIGHT, "{natural:?}");

        let mut pressed = Fixture::with_text(&"method\n".repeat(LINES));
        let short = pressed.open_hover(0.0, line, "short");
        assert!(short.height() < MINIMUM_HEIGHT, "{short:?}");
        let sash = if line == LOW_LINE {
            short.center_top()
        } else {
            short.center_bottom()
        };
        pressed.drag(1.0, sash, sash);
        assert!(is_same_rect(pressed.popup(Kind::Hover).unwrap(), short));
        pressed.frame(2.0, vec![Event::PointerGone], &[Command::HideHover]);
        assert_eq!(pressed.popup(Kind::Hover), None);
        let reopened = pressed.open_hover(3.0, line, &long);
        check("after pressing the short hover's sash", natural, reopened);

        let mut shrunk = Fixture::with_text(&"method\n".repeat(LINES));
        let before = shrunk.open_hover(0.0, line, &long);
        shrunk.drag(1.0, corner(before), before.center());
        let smaller = shrunk.popup(Kind::Hover).unwrap();
        assert!(smaller.height() < before.height() - PIXEL, "{smaller:?}");
        assert!(smaller.width() < before.width() - PIXEL, "{smaller:?}");
        shrunk.frame(2.0, vec![Event::PointerGone], &[Command::HideHover]);
        let reopened = shrunk.open_hover(3.0, line, &long);
        check("after shrinking the hover", natural, reopened);
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 크기를_바꾼_호버에서_다른_심볼로_포인터를_옮기면_내용에_맞는_크기로_열린다() {
    const LINES: usize = 20;
    const FIRST_LINE: usize = 1;
    const SECOND_LINE: usize = 17;
    const MINIMUM_HEIGHT: f32 = 100.0;
    let long = "long documentation ".repeat(40);
    let hovered = |fixture: &mut Fixture, time: f64, line: usize| {
        let point = fixture
            .geometry
            .as_ref()
            .unwrap()
            .caret_rect("method\n".len() * line + "me".len())
            .unwrap()
            .center()
            + vec2(1.0, 0.0);
        fixture.frame(time, vec![Event::PointerMoved(point)], &[]);
        fixture.frame(time + 0.2, Vec::new(), &[]);
        fixture.answer_hover(&long);
        for step in 1..5 {
            fixture.frame(time + 0.3 + f64::from(step) * 0.1, Vec::new(), &[]);
        }
        fixture.popup(Kind::Hover).unwrap()
    };
    let mut untouched = Fixture::with_text(&"method\n".repeat(LINES));
    untouched.frame(0.0, Vec::new(), &[]);
    let natural = hovered(&mut untouched, 0.1, SECOND_LINE);
    assert!(natural.height() > MINIMUM_HEIGHT, "{natural:?}");

    let mut fixture = Fixture::with_text(&"method\n".repeat(LINES));
    fixture.frame(0.0, Vec::new(), &[]);
    let first = hovered(&mut fixture, 0.1, FIRST_LINE);
    fixture.drag(1.0, first.right_bottom(), first.min);
    let least = fixture.popup(Kind::Hover).unwrap();
    assert!(least.height() < MINIMUM_HEIGHT, "{least:?}");
    let second = hovered(&mut fixture, 2.0, SECOND_LINE);
    assert_eq!(fixture.documentation.requests.len(), 2);
    assert!(is_same_rect(second, natural), "{second:?}, not {natural:?}");
}

#[test]
fn 대기표시_호버의_크기를_바꿔도_도착한_문서는_내용에_맞는_크기로_보인다() {
    const LOADING: f64 = 1.0;
    let long = "long documentation ".repeat(40);
    let natural = Fixture::new().open_hover(0.0, 0, &long);
    let mut fixture = Fixture::new();
    fixture.documentation.pending = true;
    fixture.frame(0.0, Vec::new(), &[]);
    fixture.frame(0.1, Vec::new(), &[Command::ShowHover]);
    fixture.frame(LOADING, Vec::new(), &[]);
    fixture.frame(LOADING + 0.1, Vec::new(), &[]);
    assert!(fixture.painted.iter().any(|text| text == "Loading..."));
    let loading = fixture.popup(Kind::Hover).unwrap();
    fixture.drag(1.5, loading.center_bottom(), loading.center_bottom());
    assert!(is_same_rect(fixture.popup(Kind::Hover).unwrap(), loading));
    fixture.answer_hover(&long);
    fixture.frame(2.0, Vec::new(), &[]);
    fixture.frame(2.1, Vec::new(), &[]);
    let answered = fixture.popup(Kind::Hover).unwrap();
    assert!(
        is_same_rect(answered, natural),
        "{answered:?}, not {natural:?}"
    );
}

#[test]
fn 크게_늘린_호버_뒤에는_원본처럼_그_크기까지만_내용에_맞춰_열린다() {
    const GROWTH: f32 = 60.0;
    const PIXEL: f32 = 1.0;
    let overflowing = "long documentation ".repeat(200);
    let mut fixture = Fixture::new();
    let before = fixture.open_hover(0.0, 0, &overflowing);
    let end = before.center_bottom() + vec2(0.0, GROWTH);
    fixture.drag(1.0, before.center_bottom(), end);
    let grown = fixture.popup(Kind::Hover).unwrap();
    assert!(
        (grown.height() - before.height() - GROWTH).abs() <= PIXEL,
        "{before:?} -> {grown:?}"
    );
    fixture.frame(2.0, vec![Event::PointerGone], &[Command::HideHover]);
    let short = fixture.open_hover(3.0, 0, "short");
    let natural = Fixture::new().open_hover(0.0, 0, "short");
    assert!(is_same_rect(short, natural), "{short:?}, not {natural:?}");
    fixture.frame(4.0, vec![Event::PointerGone], &[Command::HideHover]);
    let reopened = fixture.open_hover(5.0, 0, &overflowing);
    assert!(
        (reopened.height() - grown.height()).abs() <= PIXEL,
        "{reopened:?}, not {grown:?}"
    );
    let end = reopened.center_bottom() - vec2(0.0, GROWTH * 2.0);
    fixture.drag(6.0, reopened.center_bottom(), end);
    fixture.frame(7.0, vec![Event::PointerGone], &[Command::HideHover]);
    let reopened = fixture.open_hover(8.0, 0, &overflowing);
    assert!(
        (reopened.height() - before.height()).abs() <= PIXEL,
        "{reopened:?}, not {before:?}"
    );
}
