use super::*;
use crate::navigation_icons::Icons;
use taide_model::{ids::ProjectId, paths::AppPaths};
use taide_native_editor::document_symbols::{Symbol, SymbolKind};
use taide_runtime::AppState;

const SCREEN: egui::Vec2 = vec2(360.0, 180.0);
const TIME_STEP: f64 = 0.05;
const GENERATION: u64 = 42;
const TREE_ID: &str = "symbol-outline-test";
const INPUT_ID: &str = "symbol-outline-external";

struct Harness {
    context: egui::Context,
    locale: ResolvedLocale,
    appearance: Appearance,
    icons: Icons,
    external: String,
    time: f64,
}

impl Harness {
    fn new() -> Self {
        let state = AppState::new(AppPaths::new(
            std::env::temp_dir().join(format!("taide-outline-theme-{}", ProjectId::new())),
        ));
        let theme =
            taide_runtime::theme_actions::theme_get(&state, "vscode-dark-modern".into()).unwrap();
        let context = egui::Context::default();
        context.enable_accesskit();
        Self {
            context,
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
        panel: &mut Panel,
        scope: Scope<'_>,
        events: Vec<egui::Event>,
    ) -> (Output, egui::FullOutput) {
        self.time += TIME_STEP;
        let mut shown = None;
        let mut output = self.context.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)),
                time: Some(self.time),
                events,
                ..Default::default()
            },
            |ui| {
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.external)
                            .id(Id::new(INPUT_ID))
                            .desired_width(100.0),
                    );
                    let _response = ui.button("next");
                });
                shown = Some(
                    panel
                        .show(
                            ui,
                            Id::new(TREE_ID),
                            Scope {
                                key: scope.key.clone(),
                                symbols: scope.symbols,
                            },
                            &self.locale,
                            &self.appearance,
                            &mut self.icons,
                        )
                        .unwrap(),
                );
            },
        );
        output.textures_delta.clear();
        (shown.unwrap(), output)
    }
}

fn symbols() -> Vec<Symbol> {
    [
        ("Outer", None, SymbolKind::CLASS),
        ("overload", Some(0), SymbolKind::FUNCTION),
        ("overload", Some(0), SymbolKind::METHOD),
        ("inner", Some(2), SymbolKind::VARIABLE),
        ("Next", None, SymbolKind::CONSTANT),
    ]
    .into_iter()
    .enumerate()
    .map(|(index, (name, parent, kind))| Symbol {
        name: name.into(),
        detail: format!("detail {index}"),
        kind,
        tags: Vec::new(),
        parent,
        container_label: String::new(),
        bytes: 0..1,
        selection: 0..1,
    })
    .collect()
}

fn scope(symbols: &[Symbol]) -> Scope<'_> {
    Scope {
        key: Some(taide_native_editor::document::DocumentKey::File(
            "/synthetic/current.rs".into(),
        )),
        symbols: SymbolIndex {
            document: None,
            entries: Some(symbols),
            generation: GENERATION,
            is_pending: false,
        },
    }
}

#[test]
fn outline은_untitled_키에서_파일경로없이_트리를_표시하고_문서변경시_선택을_회수한다() {
    let mut harness = Harness::new();
    let mut panel = Panel::default();
    let symbols = symbols();
    let document_key =
        taide_native_editor::document::DocumentKey::Untitled(taide_model::ids::TabId::new());
    let make_scope = |key| Scope {
        key: Some(key),
        ..scope(&symbols)
    };
    let (output, _) = harness.frame(&mut panel, make_scope(document_key.clone()), Vec::new());
    assert!(!output.rows.is_empty());
    harness
        .context
        .memory_mut(|memory| memory.request_focus(Id::new(TREE_ID)));
    harness.frame(
        &mut panel,
        make_scope(document_key.clone()),
        vec![key(Key::ArrowDown)],
    );
    assert!(panel.selected.is_some());
    let next = taide_native_editor::document::DocumentKey::Untitled(taide_model::ids::TabId::new());
    harness.frame(&mut panel, make_scope(next.clone()), Vec::new());
    assert_eq!(panel.key, Some(next));
    assert!(panel.selected.is_none());
    assert!(panel.collapsed.is_empty());
}

fn key(key: Key) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: Some(key),
        pressed: true,
        repeat: false,
        modifiers: egui::Modifiers::NONE,
    }
}

fn texts(output: &egui::FullOutput) -> Vec<String> {
    output
        .shapes
        .iter()
        .filter_map(|shape| match &shape.shape {
            egui::epaint::Shape::Text(text) => Some(text.galley.job.text.clone()),
            _ => None,
        })
        .collect()
}

#[test]
fn outline의_단일_focus와_트리_키_접기_클릭은_현재_세대_심볼만_reveal한다() {
    let symbols = symbols();
    let mut h = Harness::new();
    let mut panel = Panel::default();
    let (initial, painted) = h.frame(&mut panel, scope(&symbols), Vec::new());
    assert_eq!(initial.rows.len(), 5);
    assert!(texts(&painted).iter().any(|text| text == "Outer"));
    assert!(initial.rows.iter().all(
        |(_, response)| response.rect.height() == ROW_HEIGHT && !response.sense.is_focusable()
    ));
    h.context
        .memory_mut(|memory| memory.request_focus(Id::new(TREE_ID)));
    h.frame(&mut panel, scope(&symbols), Vec::new());
    let (selected, _) = h.frame(
        &mut panel,
        scope(&symbols),
        vec![key(Key::ArrowDown), key(Key::Enter)],
    );
    assert_eq!(selected.reveal, Some((GENERATION, 0)));
    h.frame(
        &mut panel,
        scope(&symbols),
        vec![
            key(Key::ArrowRight),
            key(Key::ArrowDown),
            key(Key::ArrowLeft),
        ],
    );
    assert_eq!(
        panel.rows.iter().map(|row| row.symbol).collect::<Vec<_>>(),
        [0, 1, 2, 4]
    );
    h.frame(
        &mut panel,
        scope(&symbols),
        vec![key(Key::ArrowRight), key(Key::ArrowRight)],
    );
    assert_eq!(panel.selected.as_deref(), Some("/0/1/0"));
    let (parent, _) = h.frame(
        &mut panel,
        scope(&symbols),
        vec![key(Key::ArrowLeft), key(Key::Enter)],
    );
    assert_eq!(parent.reveal, Some((GENERATION, 2)));
    let position =
        parent.rows[0].1.rect.left_center() + vec2(BASE_INDENT + CHEVRON_SIZE / 2.0, 0.0);
    let button = |pressed| egui::Event::PointerButton {
        pos: position,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    h.frame(
        &mut panel,
        scope(&symbols),
        vec![egui::Event::PointerMoved(position), button(true)],
    );
    let (collapsed, _) = h.frame(&mut panel, scope(&symbols), vec![button(false)]);
    assert_eq!(collapsed.reveal, None);
    assert_eq!(panel.rows.len(), 2);
    assert_eq!(
        h.context.memory(|memory| memory.focused()),
        Some(Id::new(TREE_ID))
    );
    let (reset, _) = h.frame(
        &mut panel,
        Scope {
            key: Some(taide_native_editor::document::DocumentKey::File(
                "/synthetic/other.rs".into(),
            )),
            symbols: scope(&symbols).symbols,
        },
        Vec::new(),
    );
    assert_eq!(reset.reveal, None);
    assert_eq!(panel.rows.len(), 5);
    assert!(panel.collapsed.is_empty());
    assert_eq!(panel.selected, None);
}

#[test]
fn outline의_외부_입력_ime와_tab은_문자와_포커스를_탈취하지_않는다() {
    let symbols = symbols();
    let mut h = Harness::new();
    let mut panel = Panel::default();
    h.frame(&mut panel, scope(&symbols), Vec::new());
    h.context
        .memory_mut(|memory| memory.request_focus(Id::new(INPUT_ID)));
    h.frame(&mut panel, scope(&symbols), Vec::new());
    let (external, _) = h.frame(
        &mut panel,
        scope(&symbols),
        vec![
            egui::Event::Text("typed".into()),
            key(Key::ArrowDown),
            key(Key::Enter),
        ],
    );
    assert_eq!(h.external, "typed");
    assert_eq!(external.reveal, None);
    assert_eq!(panel.selected, None);
    h.context
        .memory_mut(|memory| memory.request_focus(Id::new(TREE_ID)));
    h.frame(&mut panel, scope(&symbols), Vec::new());
    h.frame(&mut panel, scope(&symbols), vec![key(Key::ArrowDown)]);
    h.frame(
        &mut panel,
        scope(&symbols),
        vec![
            egui::Event::Ime(egui::ImeEvent::Preedit {
                text: "composing".into(),
                active_range_chars: None,
            }),
            key(Key::ArrowLeft),
        ],
    );
    h.frame(&mut panel, scope(&symbols), vec![key(Key::ArrowLeft)]);
    assert_eq!(panel.rows.len(), 5);
    h.frame(
        &mut panel,
        scope(&symbols),
        vec![
            egui::Event::Ime(egui::ImeEvent::Commit("done".into())),
            key(Key::ArrowLeft),
        ],
    );
    assert_eq!(panel.rows.len(), 5);
    h.frame(&mut panel, scope(&symbols), vec![key(Key::ArrowLeft)]);
    assert_eq!(panel.rows.len(), 2);
    h.frame(&mut panel, scope(&symbols), vec![key(Key::Tab)]);
    assert_ne!(
        h.context.memory(|memory| memory.focused()),
        Some(Id::new(TREE_ID))
    );
}

fn flat_symbols(count: usize) -> Vec<Symbol> {
    (0..count)
        .map(|index| Symbol {
            name: format!("item {index}"),
            detail: String::new(),
            kind: SymbolKind::STRING,
            tags: Vec::new(),
            parent: None,
            container_label: String::new(),
            bytes: 0..1,
            selection: 0..1,
        })
        .collect()
}

#[test]
fn outline은_대량_심볼을_가상화하고_마지막_키_선택과_빈_상태를_구별한다() {
    const COUNT: usize = 5000;
    const MAX_PAINTED: usize = 50;
    let symbols = flat_symbols(COUNT);
    let mut h = Harness::new();
    let mut panel = Panel::default();
    let (initial, _) = h.frame(&mut panel, scope(&symbols), Vec::new());
    assert!(initial.rows.len() < MAX_PAINTED);
    h.context
        .memory_mut(|memory| memory.request_focus(Id::new(TREE_ID)));
    h.frame(&mut panel, scope(&symbols), Vec::new());
    let (last, _) = h.frame(
        &mut panel,
        scope(&symbols),
        vec![key(Key::ArrowUp), key(Key::Enter)],
    );
    assert_eq!(last.reveal, Some((GENERATION, COUNT - 1)));
    assert!(last.rows.iter().any(|(index, _)| *index == COUNT - 1));
    assert!(last.rows.len() < MAX_PAINTED);
    let (_, empty) = h.frame(
        &mut panel,
        Scope {
            key: Some(taide_native_editor::document::DocumentKey::File(
                "/synthetic/current.rs".into(),
            )),
            symbols: SymbolIndex::default(),
        },
        Vec::new(),
    );
    assert!(
        texts(&empty)
            .iter()
            .any(|text| text == "No symbols found in this file")
    );
    let (_, no_file) = h.frame(
        &mut panel,
        Scope {
            key: None,
            symbols: scope(&symbols).symbols,
        },
        Vec::new(),
    );
    assert!(texts(&no_file).iter().any(|text| text == "No file is open"));
}

#[test]
fn outline_목록은_스크롤하면_오른쪽_끝에_원본_10px_overlay_track과_thumb를_그린다() {
    const COUNT: usize = 200;
    const SETTLE_FRAMES: usize = 6;
    const TOLERANCE: f32 = 0.5;
    let symbols = flat_symbols(COUNT);
    let mut h = Harness::new();
    crate::ui_tokens::Tokens {
        scrollbar_thumb: Color32::from_rgb(1, 2, 3),
        scrollbar_thumb_hover: Color32::from_rgb(4, 5, 6),
        scrollbar_track: Color32::from_rgb(7, 8, 9),
        ..crate::ui_tokens::Tokens::from_visuals(&egui::Visuals::dark())
    }
    .store(&h.context);
    let mut panel = Panel::default();
    h.frame(&mut panel, scope(&symbols), Vec::new());
    h.context
        .memory_mut(|memory| memory.request_focus(Id::new(TREE_ID)));
    h.frame(&mut panel, scope(&symbols), Vec::new());
    let mut last = h.frame(&mut panel, scope(&symbols), vec![key(Key::ArrowUp)]);
    for _ in 0..SETTLE_FRAMES {
        last = h.frame(&mut panel, scope(&symbols), Vec::new());
    }
    let (shown, output) = last;
    let (_, row) = shown
        .rows
        .iter()
        .find(|(index, _)| *index == COUNT - 1)
        .expect("the last row is revealed");
    let (viewport, orientation) =
        crate::ui_scroll::inspection_area_at(&h.context, row.rect.center())
            .expect("outline-panel.tsx OverlayScrollbar");
    assert_eq!(orientation, crate::ui_scroll::Orientation::Vertical);
    let tracks = crate::ui_scroll::inspection_tracks(&h.context, &output.shapes);
    let [(track, thumb)] = tracks.as_slice() else {
        panic!("one vertical overlay track: {tracks:?}");
    };
    let close = |left: f32, right: f32| (left - right).abs() < TOLERANCE;
    assert!(close(track.width(), crate::ui_scroll::TRACK_SIZE));
    assert!(close(track.right(), viewport.right()));
    assert!(close(track.top(), viewport.top()) && close(track.bottom(), viewport.bottom()));
    assert!(close(thumb.width(), track.width()));
    assert!(thumb.top() > track.top(), "{thumb:?} {track:?}");
}

#[test]
fn 빈_outline_안내는_원본_outline_panel처럼_아이콘과_글을_8px_간격으로_패널_가로세로_가운데에_둔다()
{
    let h = Harness::new();
    let mut failures = Vec::new();
    for screen in [vec2(360.0, 520.0), vec2(240.0, 120.0)] {
        for key in [
            None,
            Some(taide_native_editor::document::DocumentKey::File(
                "/synthetic/current.rs".into(),
            )),
        ] {
            let mut panel = Panel::default();
            let mut icons = Icons::new().unwrap();
            let mut full = egui::FullOutput::default();
            for _ in 0..2 {
                full = h.context.run_ui(
                    egui::RawInput {
                        screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, screen)),
                        ..Default::default()
                    },
                    |ui| {
                        panel
                            .show(
                                ui,
                                Id::new(TREE_ID),
                                Scope {
                                    key: key.clone(),
                                    symbols: SymbolIndex {
                                        document: None,
                                        entries: Some(&[]),
                                        generation: GENERATION,
                                        is_pending: false,
                                    },
                                },
                                &h.locale,
                                &h.appearance,
                                &mut icons,
                            )
                            .unwrap();
                    },
                );
                full.textures_delta.clear();
            }
            let area = Rect::from_min_size(egui::Pos2::ZERO, screen);
            failures.extend(
                crate::button_audit::empty_state_findings(&full, area)
                    .into_iter()
                    .map(|finding| format!("{screen:?} {}: {finding}", key.is_some())),
            );
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

const SWEEP_SCALE: f32 = 2.0;
const SWEEP_PRECISION: f32 = 0.3;
const ORIGINAL_ROW_HEIGHT: f32 = 20.0;
const ORIGINAL_BASE_INDENT: f32 = 8.0;
const ORIGINAL_DEPTH_INDENT: f32 = 16.0;
const ORIGINAL_CHEVRON: f32 = 12.0;
const ORIGINAL_KIND_ICON: f32 = 14.0;
const ORIGINAL_ROW_GAP: f32 = 6.0;
const ORIGINAL_PADDING_RIGHT: f32 = 8.0;
const ORIGINAL_TEXT_SIZE: f32 = 12.0;
const LONG_NAME: &str = "synthetic_symbol_with_a_name_longer_than_the_side_panel";
const LONG_DETAIL: &str = "fn(first: Synthetic, second: Synthetic) -> Synthetic";
const SWEEP_MEASURED: usize = 28;

fn sweep_symbols() -> Vec<Symbol> {
    let mut symbols = symbols();
    symbols[4].name = LONG_NAME.into();
    symbols[4].detail = String::new();
    for name in [LONG_NAME, "a"] {
        symbols.push(Symbol {
            name: name.into(),
            detail: LONG_DETAIL.into(),
            parent: Some(2),
            ..symbols[3].clone()
        });
    }
    symbols
}

#[test]
fn outline_심볼_행은_원본_flex_items_center_gap_1_5처럼_깊이마다_16px_들여쓰고_접기_화살표_12_종류_아이콘_14_이름_세부_글이_20px_행_가운데다()
 {
    let symbols = sweep_symbols();
    let mut h = Harness::new();
    h.context.set_pixels_per_point(SWEEP_SCALE);
    let mut panel = Panel::default();
    let mut found = Vec::new();
    let mut measured = 0;
    for is_collapsed in [false, true] {
        if is_collapsed {
            panel.toggle(0);
        }
        h.frame(&mut panel, scope(&symbols), Vec::new());
        let (output, drawing) = h.frame(&mut panel, scope(&symbols), Vec::new());
        let mut previous: Option<Rect> = None;
        for ((symbol, response), row) in output.rows.iter().zip(&panel.rows) {
            assert_eq!(*symbol, row.symbol);
            let symbol = &symbols[*symbol];
            let area = response.rect;
            let what = format!(
                "{} depth {} collapsed {is_collapsed}",
                symbol.name, row.depth
            );
            let mut expect = |side: &str, actual: f32, wanted: f32| {
                if (actual - wanted).abs() > SWEEP_PRECISION {
                    found.push(format!("{what} {side}: {actual} instead of {wanted}"));
                }
            };
            expect("height", area.height(), ORIGINAL_ROW_HEIGHT);
            if let Some(previous) = previous {
                expect("top", area.top(), previous.bottom());
            }
            previous = Some(area);
            let mut content = crate::button_audit::content(&drawing, area);
            content.sort_by(|a, b| a.rect.left().total_cmp(&b.rect.left()));
            let (icons, texts): (Vec<_>, Vec<_>) = content
                .into_iter()
                .partition(|content| content.kind == crate::button_audit::Kind::Icon);
            assert_eq!(icons.len(), 1 + usize::from(row.has_children), "{what}");
            assert_eq!(
                texts.len(),
                1 + usize::from(!symbol.detail.is_empty()),
                "{what}"
            );
            measured += icons.len() + texts.len();
            let left =
                area.left() + ORIGINAL_BASE_INDENT + row.depth as f32 * ORIGINAL_DEPTH_INDENT;
            for item in icons.iter().chain(&texts) {
                expect(
                    &format!("{:?} center", item.kind),
                    item.rect.center().y,
                    area.center().y,
                );
            }
            if row.has_children {
                expect("chevron left", icons[0].rect.left(), left);
                expect("chevron width", icons[0].rect.width(), ORIGINAL_CHEVRON);
                expect("chevron height", icons[0].rect.height(), ORIGINAL_CHEVRON);
                assert_eq!(icons[0].color, h.appearance.foreground);
            }
            let kind = icons[icons.len() - 1];
            let kind_left = left + ORIGINAL_CHEVRON + ORIGINAL_ROW_GAP;
            expect("kind left", kind.rect.left(), kind_left);
            expect("kind width", kind.rect.width(), ORIGINAL_KIND_ICON);
            expect("kind height", kind.rect.height(), ORIGINAL_KIND_ICON);
            assert_eq!(kind.color, h.appearance.muted);
            let name_left = kind_left + ORIGINAL_KIND_ICON + ORIGINAL_ROW_GAP;
            let natural = [&symbol.name, &symbol.detail].map(|text| {
                h.context.fonts_mut(|fonts| {
                    fonts
                        .layout_no_wrap(
                            text.clone(),
                            FontId::proportional(ORIGINAL_TEXT_SIZE),
                            Color32::WHITE,
                        )
                        .size()
                        .x
                })
            });
            let limit = area.right() - ORIGINAL_PADDING_RIGHT;
            let available = limit
                - name_left
                - if symbol.detail.is_empty() {
                    0.0
                } else {
                    ORIGINAL_ROW_GAP
                };
            let shrink = (available / (natural[0] + natural[1])).min(1.0);
            expect("name left", texts[0].rect.left(), name_left);
            assert_eq!(texts[0].color, h.appearance.foreground);
            let is_cut = shrink < 1.0;
            for (index, text) in texts.iter().enumerate() {
                let room = natural[index] * shrink;
                if text.rect.width() > room + SWEEP_PRECISION {
                    expect(&format!("text {index} width"), text.rect.width(), room);
                }
                if !is_cut {
                    expect(&format!("text {index} width"), text.rect.width(), room);
                }
            }
            if let Some(detail) = texts.get(1) {
                expect(
                    "detail left",
                    detail.rect.left(),
                    name_left + natural[0] * shrink + ORIGINAL_ROW_GAP,
                );
                assert_eq!(detail.color, h.appearance.muted);
            }
            if texts[texts.len() - 1].rect.right() > limit + SWEEP_PRECISION {
                found.push(format!("{what}: text passes pr-2 {limit}"));
            }
        }
    }
    assert_eq!(measured, SWEEP_MEASURED);
    assert!(found.is_empty(), "{found:#?}");
}

#[test]
fn 고른_심볼_행도_포인터를_올리면_원본_hover처럼_item_hover_색으로_바뀐다() {
    let symbols = symbols();
    let mut h = Harness::new();
    let mut panel = Panel::default();
    h.frame(&mut panel, scope(&symbols), Vec::new());
    panel.select(0);
    let (output, _) = h.frame(&mut panel, scope(&symbols), Vec::new());
    let row = output.rows[0].1.rect;
    let fill = |drawing: &egui::FullOutput| {
        drawing
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Rect(shape) if shape.rect == row => Some(shape.fill),
                _ => None,
            })
    };
    let (_, resting) = h.frame(&mut panel, scope(&symbols), Vec::new());
    assert_eq!(fill(&resting), Some(h.appearance.focused));
    let hover = vec![egui::Event::PointerMoved(row.center())];
    h.frame(&mut panel, scope(&symbols), hover);
    let (_, hovered) = h.frame(&mut panel, scope(&symbols), Vec::new());
    assert_eq!(fill(&hovered), Some(h.appearance.hover));
    assert_ne!(h.appearance.hover, h.appearance.focused);
}

#[test]
fn outline_행의_이름과_세부_글은_원본_text_xs_16px_줄_상자_가운데에_그린다() {
    let symbols = sweep_symbols();
    let mut h = Harness::new();
    let mut panel = Panel::default();
    h.frame(&mut panel, scope(&symbols), Vec::new());
    let (output, drawing) = h.frame(&mut panel, scope(&symbols), Vec::new());
    let mut measured = 0;
    let mut failures = Vec::new();
    for (index, response) in &output.rows {
        for content in crate::button_audit::content(&drawing, response.rect) {
            if content.kind == crate::button_audit::Kind::Text {
                measured += 1;
                if content.rect.height() != 16.0 {
                    failures.push(format!("{index}: {:?}", content.rect));
                }
            }
        }
    }
    let screen = Rect::from_min_size(egui::Pos2::ZERO, SCREEN);
    failures.extend(crate::button_audit::line_box_findings(&drawing, screen));
    assert!(measured > 0 && failures.is_empty(), "{failures:#?}");
}
