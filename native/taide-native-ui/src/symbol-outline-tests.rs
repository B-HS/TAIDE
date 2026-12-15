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
