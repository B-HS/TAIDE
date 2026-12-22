use super::*;
use egui::{RawInput, ViewportId, ViewportInfo, pos2, vec2};

const SCREEN: [f32; 2] = [400.0, 300.0];
const AUXILIARY: &str = "synthetic-auxiliary-window";
const OVERLAY_OUTPUT: u8 = 7;
const COLORS: FallbackColors = FallbackColors {
    background: Color32::BLACK,
    foreground: Color32::WHITE,
    muted: Color32::GRAY,
};

#[derive(Debug, PartialEq)]
enum Seen {
    Shown,
    Caught,
    Fallback,
}

fn render(context: &egui::Context, viewport: ViewportId) -> Seen {
    rendered(context, viewport).0
}

fn rendered(context: &egui::Context, viewport: ViewportId) -> (Seen, egui::FullOutput) {
    rendered_with(context, viewport, Vec::new())
}

fn rendered_with(
    context: &egui::Context,
    viewport: ViewportId,
    events: Vec<egui::Event>,
) -> (Seen, egui::FullOutput) {
    let mut seen = None;
    let mut output = context.run_ui(
        RawInput {
            viewport_id: viewport,
            viewports: std::iter::once((viewport, ViewportInfo::default())).collect(),
            screen_rect: Some(screen()),
            events,
            ..Default::default()
        },
        |ui| {
            let rect = ui.max_rect();
            seen = Some(
                match show(
                    ui,
                    rect,
                    Region::SidebarPanel,
                    COLORS,
                    &|key| key.to_owned(),
                    |_| (),
                ) {
                    Outcome::Shown(()) => Seen::Shown,
                    Outcome::Caught => Seen::Caught,
                    Outcome::Fallback => Seen::Fallback,
                },
            );
        },
    );
    output.textures_delta.clear();
    (seen.expect("boundary was drawn"), output)
}

fn screen() -> Rect {
    Rect::from_min_size(pos2(0.0, 0.0), vec2(SCREEN[0], SCREEN[1]))
}

const ORIGINAL_SCROLLBAR_SIZE: f32 = 10.0;
const ORIGINAL_SCROLLBAR_THUMB_RADIUS: u8 = 5;
const SCROLLBAR_THUMB: Color32 = Color32::from_rgb(45, 46, 47);
const TOLERANCE: f32 = 0.01;

#[test]
fn 개발_빌드의_stack이_넘치면_원본_pre_overflow_auto처럼_오른쪽_10px_둥근_세로_막대를_그린다() {
    let context = egui::Context::default();
    crate::ui_tokens::Tokens {
        scrollbar_thumb: SCROLLBAR_THUMB,
        ..crate::ui_tokens::Tokens::resolve(&context)
    }
    .store(&context);
    let overflowing = (0..TALL_STACK_LINES)
        .map(|line| {
            format!(
                "{SYNTHETIC_FRAME} {line} {}",
                WIDE_STACK_GLYPH.repeat(WIDE_STACK_COLUMNS)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    let output = fallback_with_stack(&context, &overflowing);
    let stack = stack_box(&output, &overflowing);
    assert!(
        stack.text.width() > SCREEN[0] && stack.text.height() > STACK_MAX_HEIGHT,
        "{stack:?}"
    );
    let description = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == DESCRIPTION_KEY => {
                Some(text.galley.rect.translate(text.pos.to_vec2()))
            }
            _ => None,
        })
        .expect("description");
    let thumbs = output
        .shapes
        .iter()
        .filter_map(|clipped| match &clipped.shape {
            egui::Shape::Rect(rect) if rect.fill == SCROLLBAR_THUMB => Some(rect.clone()),
            _ => None,
        })
        .collect::<Vec<_>>();
    let vertical = thumbs
        .iter()
        .find(|thumb| (thumb.rect.width() - ORIGINAL_SCROLLBAR_SIZE).abs() < TOLERANCE)
        .unwrap_or_else(|| panic!("a vertical thumb on the stack: {thumbs:?}"));
    assert!(
        (vertical.rect.right() - SCREEN[0]).abs() < TOLERANCE
            && (vertical.rect.top() - (description.bottom() + GAP)).abs() < TOLERANCE,
        "the bar takes the right 10px of the max-w-full stack box below the description: \
         {vertical:?} {description:?}"
    );
    assert_eq!(
        vertical.corner_radius,
        egui::CornerRadius::same(ORIGINAL_SCROLLBAR_THUMB_RADIUS)
    );
}

const SYNTHETIC_STACK: &str = "panicked at src/synthetic.rs:1:1:\nsynthetic stack";
const SYNTHETIC_FRAME: &str = "synthetic frame";
const WIDE_STACK_GLYPH: &str = "x";
const WIDE_STACK_COLUMNS: usize = 120;
const TALL_STACK_LINES: usize = 20;
const SETTLE_FRAMES: usize = 2;
const BAR_END_INSET: f32 = 1.0;
const PIXEL: f32 = crate::button_audit::TOLERANCE;
const BAR: f32 = crate::ui_scroll::DEFAULT_BAR_SIZE;

#[derive(Debug)]
struct StackBox {
    text: Rect,
    viewport: Rect,
    bars: Vec<Rect>,
}

impl StackBox {
    fn rect(&self) -> Rect {
        self.bars
            .iter()
            .fold(self.viewport, |rect, bar| rect.union(*bar))
    }
}

fn is_near(a: egui::Pos2, b: egui::Pos2) -> bool {
    (a - b).abs().max_elem() <= PIXEL
}

fn stack_frame(context: &egui::Context, events: Vec<egui::Event>) -> egui::FullOutput {
    let (seen, output) = rendered_with(context, ViewportId::ROOT, events);
    assert_eq!(seen, Seen::Fallback);
    output
}

fn stack_fallback(stack: &str) -> (egui::Context, egui::FullOutput) {
    let context = egui::Context::default();
    let output = fallback_with_stack(&context, stack);
    (context, output)
}

fn fallback_with_stack(context: &egui::Context, stack: &str) -> egui::FullOutput {
    context.enable_accesskit();
    let (id, mut state) = mounted_state(context, Region::SidebarPanel, egui::Id::NULL);
    state.failure = Some(Failure {
        stack: Some(stack.to_owned()),
        is_focus_pending: false,
    });
    context.data_mut(|data| data.insert_temp(id, state));
    let mut output = stack_frame(context, Vec::new());
    for _ in 1..SETTLE_FRAMES {
        output = stack_frame(context, Vec::new());
    }
    output
}

fn stack_box(output: &egui::FullOutput, stack: &str) -> StackBox {
    let (text, viewport) = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(text) if text.galley.text() == stack => Some((
                text.galley.rect.translate(text.pos.to_vec2()),
                clipped.clip_rect,
            )),
            _ => None,
        })
        .expect("the stack is painted");
    let bars = output
        .platform_output
        .accesskit_update
        .as_ref()
        .expect("accesskit is enabled")
        .nodes
        .iter()
        .filter(|(_, node)| node.role() == egui::accesskit::Role::ScrollBar)
        .filter_map(|(_, node)| node.bounds())
        .map(|bounds| {
            Rect::from_min_max(
                pos2(bounds.x0 as f32, bounds.y0 as f32),
                pos2(bounds.x1 as f32, bounds.y1 as f32),
            )
        })
        .collect();
    StackBox {
        text,
        viewport,
        bars,
    }
}

#[test]
fn 개발_빌드의_stack이_좁고_낮으면_원본_pre처럼_내용_크기_상자가_되어_fallback_묶음과_함께_가운데에_놓인다()
 {
    let (_, output) = stack_fallback(SYNTHETIC_STACK);
    let stack = stack_box(&output, SYNTHETIC_STACK);
    assert!(stack.bars.is_empty(), "{stack:?}");
    assert!(
        is_near(stack.viewport.min, stack.text.min)
            && (stack.viewport.size() - stack.text.size()).abs().max_elem() <= PIXEL,
        "the box is the size of its text and starts where it does: {stack:?}"
    );
    assert!(
        (stack.viewport.center().x - screen().center().x).abs() <= PIXEL,
        "the box is centered in the region: {stack:?}"
    );
    let findings = crate::button_audit::empty_state_findings(&output, screen());
    assert!(findings.is_empty(), "{findings:#?}");
}

#[test]
fn 개발_빌드의_stack이_영역보다_넓으면_첫_글자가_영역_안_상자_왼쪽에서_시작하고_가로_막대로_줄_끝까지_스크롤된다()
 {
    let wide = format!(
        "{SYNTHETIC_STACK}\n{}",
        WIDE_STACK_GLYPH.repeat(WIDE_STACK_COLUMNS)
    );
    let (context, output) = stack_fallback(&wide);
    let stack = stack_box(&output, &wide);
    assert!(stack.text.width() > screen().width(), "{stack:?}");
    let [bar] = stack.bars.as_slice() else {
        panic!("one horizontal bar: {stack:?}");
    };
    assert!(
        (bar.height() - BAR).abs() <= PIXEL && bar.width() > bar.height(),
        "{stack:?}"
    );
    let boxed = stack.rect();
    assert!(
        boxed.left() >= screen().left() - PIXEL && boxed.right() <= screen().right() + PIXEL,
        "the max-w-full box stays inside the region: {stack:?}"
    );
    assert!(
        (stack.text.left() - stack.viewport.left()).abs() <= PIXEL,
        "the first glyph starts at the box's left edge: {stack:?}"
    );
    let findings = crate::button_audit::empty_state_findings(&output, screen());
    assert!(findings.is_empty(), "{findings:#?}");

    let end = pos2(bar.right() - BAR_END_INSET, bar.center().y);
    let press = |pressed| egui::Event::PointerButton {
        pos: end,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::default(),
    };
    stack_frame(&context, vec![egui::Event::PointerMoved(end), press(true)]);
    stack_frame(&context, vec![press(false)]);
    let output = stack_frame(&context, Vec::new());
    let scrolled = stack_box(&output, &wide);
    assert!(
        (scrolled.text.right() - scrolled.viewport.right()).abs() <= PIXEL,
        "the end of the line shows at the box's right edge: {scrolled:?}"
    );
}

#[test]
fn 개발_빌드의_stack이_128px보다_높으면_원본_max_h_32처럼_128px_상자에_세로_막대를_두고_fallback_묶음은_가운데에_남는다()
 {
    let tall = (0..TALL_STACK_LINES)
        .map(|line| format!("{SYNTHETIC_FRAME} {line}"))
        .collect::<Vec<_>>()
        .join("\n");
    let (_, output) = stack_fallback(&tall);
    let stack = stack_box(&output, &tall);
    assert!(stack.text.height() > STACK_MAX_HEIGHT, "{stack:?}");
    let [bar] = stack.bars.as_slice() else {
        panic!("one vertical bar: {stack:?}");
    };
    assert!(
        (bar.width() - BAR).abs() <= PIXEL && bar.height() > bar.width(),
        "{stack:?}"
    );
    let boxed = stack.rect();
    assert!(
        (boxed.height() - STACK_MAX_HEIGHT).abs() <= PIXEL
            && (boxed.width() - (stack.text.width() + BAR)).abs() <= PIXEL,
        "max-h-32 box of the text's width and its bar: {stack:?}"
    );
    assert!(
        is_near(stack.text.min, stack.viewport.min),
        "the text starts at the box's top left: {stack:?}"
    );
    let findings = crate::button_audit::empty_state_findings(&output, screen());
    assert!(findings.is_empty(), "{findings:#?}");
}

const SWEPT_STACK_LINES: [usize; 4] = [1, 6, 20, 80];
const SWEPT_STACK_COLUMNS: [usize; 4] = [4, 40, 80, 400];

#[test]
fn 개발_빌드의_stack_줄_수와_줄_길이가_달라도_상자는_영역_폭과_128px_안이고_fallback_묶음은_가운데에_놓인다()
 {
    let texts = SWEPT_STACK_LINES
        .into_iter()
        .flat_map(|lines| {
            SWEPT_STACK_COLUMNS
                .into_iter()
                .map(move |columns| (lines, columns))
        })
        .map(|(lines, columns)| {
            let swept = (0..lines)
                .map(|line| {
                    format!(
                        "{SYNTHETIC_FRAME} {line} {}",
                        WIDE_STACK_GLYPH.repeat(columns)
                    )
                })
                .collect::<Vec<_>>()
                .join("\n");
            let (_, output) = stack_fallback(&swept);
            let stack = stack_box(&output, &swept);
            let boxed = stack.rect();
            assert!(
                boxed.width() <= SCREEN[0] + PIXEL && boxed.height() <= STACK_MAX_HEIGHT + PIXEL,
                "{lines} lines of {columns} columns: {stack:?}"
            );
            let findings = crate::button_audit::empty_state_findings(&output, screen());
            assert!(
                findings.is_empty(),
                "{lines} lines of {columns} columns: {findings:#?}"
            );
            stack.text
        })
        .collect::<Vec<_>>();
    assert!(
        texts
            .iter()
            .any(|text| text.width() > SCREEN[0] && screen().contains(text.center()))
            && texts.iter().any(|text| !screen().contains(text.center())),
        "the sweep holds whole stacks wider than the region centered inside it and stacks \
         centered outside it: {texts:?}"
    );
}

const RAIL: Rect = Rect {
    min: pos2(0.0, 0.0),
    max: pos2(56.0, 600.0),
};
const ORIGINAL_FALLBACK_PADDING: f32 = 16.0;
const CJK_FONT_NAME: &str = "cjk-fixture";
const KOREAN_FONT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../taide-native-app/tests/fixtures/fonts/NotoSansKR-Variable.ttf"
);
const JAPANESE_FONT: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../taide-native-app/tests/fixtures/fonts/NotoSansJP-Variable.ttf"
);

type Catalog = std::sync::OnceLock<std::collections::BTreeMap<String, String>>;

fn translated(catalog: &'static Catalog, source: &str, key: &str) -> String {
    catalog
        .get_or_init(|| serde_json::from_str(source).unwrap())
        .get(key)
        .cloned()
        .unwrap_or_else(|| key.to_owned())
}

fn english(key: &str) -> String {
    static CATALOG: Catalog = Catalog::new();
    translated(
        &CATALOG,
        include_str!("../../../crates/taide-locale/resources/locales/en.json"),
        key,
    )
}

fn korean(key: &str) -> String {
    static CATALOG: Catalog = Catalog::new();
    translated(
        &CATALOG,
        include_str!("../../../crates/taide-locale/resources/locales/ko.json"),
        key,
    )
}

fn japanese(key: &str) -> String {
    static CATALOG: Catalog = Catalog::new();
    translated(
        &CATALOG,
        include_str!("../../../crates/taide-locale/resources/locales/ja.json"),
        key,
    )
}

fn with_cjk_font(context: &egui::Context, path: &str) {
    let mut fonts = egui::FontDefinitions::default();
    fonts.font_data.insert(
        CJK_FONT_NAME.to_owned(),
        Arc::new(egui::FontData::from_owned(std::fs::read(path).unwrap())),
    );
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .push(CJK_FONT_NAME.to_owned());
    context.set_fonts(fonts);
}

fn rail_fallback(context: &egui::Context, text: &dyn Fn(&str) -> String) -> egui::FullOutput {
    context.enable_accesskit();
    let (id, mut state) = mounted_state(context, Region::ActivityBar, egui::Id::NULL);
    state.failure = Some(Failure {
        stack: None,
        is_focus_pending: false,
    });
    context.data_mut(|data| data.insert_temp(id, state));
    let mut output = egui::FullOutput::default();
    for _ in 0..SETTLE_FRAMES {
        let mut seen = None;
        output = context.run_ui(
            RawInput {
                screen_rect: Some(RAIL.union(screen())),
                ..Default::default()
            },
            |ui| {
                seen = Some(matches!(
                    show(ui, RAIL, Region::ActivityBar, COLORS, text, |_| ()),
                    Outcome::Fallback
                ));
            },
        );
        output.textures_delta.clear();
        assert_eq!(seen, Some(true));
    }
    output
}

fn painted_text<'a>(
    output: &'a egui::FullOutput,
    text: &str,
) -> Option<&'a egui::epaint::TextShape> {
    output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            egui::Shape::Text(shape) if shape.galley.text() == text => Some(shape),
            _ => None,
        })
}

fn galley_rows(galley: &Galley) -> Vec<String> {
    galley
        .rows
        .iter()
        .map(|row| row.glyphs.iter().map(|glyph| glyph.chr).collect())
        .collect()
}

fn widest_word(context: &egui::Context, text: &str, font_id: &FontId) -> f32 {
    text.split_whitespace()
        .map(|word| {
            context.fonts_mut(|fonts| {
                fonts
                    .layout_no_wrap(word.to_owned(), font_id.clone(), Color32::WHITE)
                    .size()
                    .x
            })
        })
        .fold(0.0, f32::max)
}

#[test]
fn 좁은_rail의_fallback_글은_원본_p_4_text_center처럼_단어_사이에서만_줄을_바꾸고_rail_안_가운데에_놓인다()
 {
    let context = egui::Context::default();
    let output = rail_fallback(&context, &english);
    let mut failures = crate::button_audit::empty_state_findings(&output, RAIL);
    for key in [Region::ActivityBar.label_key(), DESCRIPTION_KEY] {
        let text = english(key);
        let Some(shape) = painted_text(&output, &text) else {
            failures.push(format!("{text:?} is not painted"));
            continue;
        };
        let rect = shape.galley.rect.translate(shape.pos.to_vec2());
        let rows = galley_rows(&shape.galley);
        let font_id = &shape.galley.job.sections[0].format.font_id;
        let widest = widest_word(&context, &text, font_id);
        let words = rows
            .iter()
            .flat_map(|row| row.split_whitespace().map(str::to_owned))
            .collect::<Vec<_>>();
        if words != text.split_whitespace().collect::<Vec<_>>() {
            failures.push(format!("{text:?} breaks inside a word: {rows:?}"));
        }
        let line_box = (RAIL.width() - ORIGINAL_FALLBACK_PADDING * 2.0).max(widest);
        if rows.len() < 2 || rect.width() > line_box + PIXEL {
            failures.push(format!(
                "{text:?} {rect:?} does not wrap at the p-4 line box {line_box}: {rows:?}"
            ));
        }
        let is_spilling_word = widest > RAIL.width();
        if (!is_spilling_word && !RAIL.contains_rect(rect))
            || (rect.center().x - RAIL.center().x).abs() > PIXEL
        {
            failures.push(format!(
                "{text:?} {rect:?} is not centered inside {RAIL:?} (widest word {widest})"
            ));
        }
    }
    let retry = english(RETRY_KEY);
    let buttons = crate::button_audit::buttons(&output, RAIL);
    match buttons.iter().find(|button| button.label == retry) {
        Some(button) if (button.rect.center().x - RAIL.center().x).abs() <= PIXEL => {}
        button => failures.push(format!("{retry} button inside the rail: {button:?}")),
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

fn cjk_rail_findings(
    font: &str,
    text: &dyn Fn(&str) -> String,
    line_box: Option<f32>,
) -> Vec<String> {
    let context = egui::Context::default();
    with_cjk_font(&context, font);
    let output = rail_fallback(&context, text);
    let mut failures = crate::button_audit::empty_state_findings(&output, RAIL);
    for key in [Region::ActivityBar.label_key(), DESCRIPTION_KEY] {
        let label = text(key);
        let Some(shape) = painted_text(&output, &label) else {
            failures.push(format!("{label:?} is not painted"));
            continue;
        };
        if key == DESCRIPTION_KEY {
            let font_id = &shape.galley.job.sections[0].format.font_id;
            assert!(
                widest_word(&context, &label, font_id) > RAIL.width(),
                "{label:?} has a space-separated word wider than the rail"
            );
        }
        let rect = shape.galley.rect.translate(shape.pos.to_vec2());
        let rows = galley_rows(&shape.galley);
        if rows.len() < 2 || line_box.is_some_and(|line_box| rect.width() > line_box + PIXEL) {
            failures.push(format!(
                "{label:?} {rect:?} does not wrap between characters at {line_box:?}: {rows:?}"
            ));
        }
        if !RAIL.contains_rect(rect) || (rect.center().x - RAIL.center().x).abs() > PIXEL {
            failures.push(format!(
                "{label:?} {rect:?} is not centered inside {RAIL:?}: {rows:?}"
            ));
        }
    }
    let retry = text(RETRY_KEY);
    let nowrap_spill = RAIL.expand2(vec2(RAIL.width(), 0.0));
    let buttons = crate::button_audit::buttons(&output, nowrap_spill);
    match buttons.iter().find(|button| button.label == retry) {
        Some(button) if (button.rect.center().x - RAIL.center().x).abs() <= PIXEL => {}
        button => failures.push(format!("{retry} button centered on the rail: {button:?}")),
    }
    failures
}

#[test]
fn 좁은_rail의_ko_fallback_글은_원본처럼_한글_음절_사이에서_p_4_줄_상자로_줄을_바꿔_rail_안_가운데에_놓인다()
 {
    let failures = cjk_rail_findings(
        KOREAN_FONT,
        &korean,
        Some(RAIL.width() - ORIGINAL_FALLBACK_PADDING * 2.0),
    );
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn 좁은_rail의_ja_fallback_글은_한자_가나_사이에서_줄을_바꿔_rail_안_가운데에_놓인다() {
    let failures = cjk_rail_findings(JAPANESE_FONT, &japanese, None);
    assert!(failures.is_empty(), "{failures:#?}");
}

#[test]
fn reset_viewport는_그_창의_fallback만_지우고_다른_창은_유지한다() {
    let context = egui::Context::default();
    let auxiliary = ViewportId::from_hash_of(AUXILIARY);
    for viewport in [ViewportId::ROOT, auxiliary] {
        assert_eq!(render(&context, viewport), Seen::Shown);
        inject_panic(&context, Region::SidebarPanel);
        assert_ne!(render(&context, viewport), Seen::Shown);
        assert_eq!(render(&context, viewport), Seen::Fallback);
    }

    reset_viewport(&context, ViewportId::ROOT);
    assert_eq!(render(&context, ViewportId::ROOT), Seen::Shown);
    assert_eq!(render(&context, auxiliary), Seen::Fallback);
    assert_eq!(render(&context, ViewportId::ROOT), Seen::Shown);

    reset_viewport(&context, auxiliary);
    assert_eq!(render(&context, auxiliary), Seen::Shown);
}

#[test]
fn paint_point는_가장_안쪽_경계의_주입만_그_자리에서_터뜨리고_뒤의_출력과_바깥_경계를_남긴다() {
    let context = egui::Context::default();
    let inner = egui::Id::new("synthetic-inner-instance");
    let mut outer_seen = Vec::new();
    let mut inner_seen = Vec::new();
    let mut after_point = Vec::new();
    for armed in [false, true, false] {
        if armed {
            inject_paint_panic(&context, Region::SidebarPanel, inner);
            inject_paint_panic(&context, Region::App, egui::Id::NULL);
        }
        let mut output = context.run_ui(RawInput::default(), |ui| {
            let rect = ui.max_rect();
            let outer = show(ui, rect, Region::App, COLORS, &|key| key.to_owned(), |ui| {
                let inner = show_instance(
                    ui,
                    rect,
                    (Region::SidebarPanel, inner),
                    COLORS,
                    &|key| key.to_owned(),
                    |ui| {
                        paint_point(ui.ctx());
                        after_point.push(armed);
                    },
                );
                inner_seen.push(match inner {
                    Outcome::Shown(()) => Seen::Shown,
                    Outcome::Caught => Seen::Caught,
                    Outcome::Fallback => Seen::Fallback,
                });
            });
            outer_seen.push(matches!(outer, Outcome::Shown(())));
        });
        output.textures_delta.clear();
    }
    assert!(!after_point.contains(&true));
    assert_eq!(inner_seen.first(), Some(&Seen::Shown));
    assert!(inner_seen.contains(&Seen::Caught));
    assert_eq!(inner_seen.last(), Some(&Seen::Fallback));
    assert!(outer_seen.iter().all(|shown| *shown));
    assert_eq!(
        context.data_mut(|data| {
            data.remove_temp::<bool>(egui::Id::new((
                PAINT_INJECTION_KEY,
                Region::App,
                egui::Id::NULL,
            )))
        }),
        Some(true)
    );
}

#[test]
fn catch_outside는_panic을_그_경계의_실패로_기록해_같은_frame_다음_pass부터_fallback을_그리고_fallback_동안_건너뛰며_uncaught는_전파한다()
 {
    let context = egui::Context::default();
    let root = (Region::App, egui::Id::NULL);
    let mut passes = Vec::new();
    for should_panic in [false, true, false] {
        let mut output = context.run_ui(RawInput::default(), |ui| {
            let rect = ui.max_rect();
            let shown = match show_instance(ui, rect, root, COLORS, &|key| key.to_owned(), |_| ()) {
                Outcome::Shown(()) => Seen::Shown,
                Outcome::Caught => Seen::Caught,
                Outcome::Fallback => Seen::Fallback,
            };
            let mut is_painted = false;
            let painted = catch_outside(ui.ctx(), root, || {
                is_painted = true;
                assert!(!should_panic, "synthetic overlay panic");
                OVERLAY_OUTPUT
            });
            passes.push((should_panic, shown, is_painted, painted));
        });
        output.textures_delta.clear();
    }
    assert_eq!(
        passes,
        [
            (false, Seen::Shown, true, Some(OVERLAY_OUTPUT)),
            (true, Seen::Shown, true, None),
            (true, Seen::Fallback, false, None),
            (false, Seen::Fallback, false, None),
        ]
    );
    assert!(is_fallback_shown(&context, root));
    let other = (Region::App, egui::Id::new("synthetic-uncaught-window"));
    let escaped = std::panic::catch_unwind(AssertUnwindSafe(|| {
        catch_outside(&context, other, || {
            uncaught(|| panic!("synthetic host panic"))
        })
    }));
    assert!(escaped.is_err_and(|payload| is_uncaught(&*payload)));
    assert!(!is_fallback_shown(&context, other));
}

#[test]
fn fallback의_이름과_설명은_원본_text_sm과_text_xs_줄_상자의_세로_가운데에_그린다() {
    let context = egui::Context::default();
    let output = rail_fallback(&context, &|key| key.to_owned());
    let buttons = crate::button_audit::buttons(&output, egui::Rect::EVERYTHING);
    let [retry] = &buttons[..] else {
        panic!("one retry button: {buttons:?}");
    };
    let mut bottom = retry.rect.top() - GAP;
    for text in [DESCRIPTION_KEY, Region::ActivityBar.label_key()] {
        let shape = painted_text(&output, text).unwrap();
        let height = shape.galley.size().y;
        let painted = crate::line_text::content_area(shape).center().y;
        assert!(
            (painted - bottom + height / 2.0).abs() <= crate::line_text::tests::HALF_PIXEL,
            "{text}: {painted} in a {height} box ending at {bottom}"
        );
        bottom -= height + GAP;
    }
}
