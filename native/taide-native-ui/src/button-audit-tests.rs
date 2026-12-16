use egui::{FontId, Pos2, RawInput, Sense, Vec2, WidgetInfo, WidgetType, vec2};

use super::*;
use crate::lucide_icons::{self, Lucide};

const SCREEN: Vec2 = vec2(400.0, 200.0);
const BOX: Vec2 = vec2(120.0, 36.0);
const SMALL_HEIGHT: f32 = 32.0;
const ICON: f32 = 16.0;
const GAP: f32 = 8.0;
const FONT: f32 = 14.0;
const TEXT_COLOR: Color32 = Color32::from_rgb(230, 230, 230);
const OTHER_COLOR: Color32 = Color32::from_rgb(0, 0, 0);
const TOP_OFFSET: f32 = -8.0;

struct Painted {
    label: &'static str,
    rect: Rect,
    offset_y: f32,
    icon: Option<Color32>,
}

fn painted(label: &'static str, min: Pos2, size: Vec2) -> Painted {
    Painted {
        label,
        rect: Rect::from_min_size(min, size),
        offset_y: 0.0,
        icon: Some(TEXT_COLOR),
    }
}

fn audit(scene: &[Painted]) -> (Vec<Button>, Vec<String>) {
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
            ..Default::default()
        },
        |ui| {
            for button in scene {
                let response = ui.interact(button.rect, ui.id().with(button.label), Sense::click());
                response
                    .widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, button.label));
                let galley = ui.painter().layout_no_wrap(
                    button.label.to_owned(),
                    FontId::proportional(FONT),
                    TEXT_COLOR,
                );
                let width = ICON + GAP + galley.size().x;
                let center = button.rect.center() + vec2(0.0, button.offset_y);
                let left = center.x - width / 2.0;
                if let Some(color) = button.icon {
                    lucide_icons::paint(
                        ui.painter(),
                        Rect::from_center_size(
                            egui::pos2(left + ICON / 2.0, center.y),
                            Vec2::splat(ICON),
                        ),
                        Lucide::X,
                        color,
                    );
                }
                let top = center.y - galley.size().y / 2.0;
                ui.painter()
                    .galley(egui::pos2(left + ICON + GAP, top), galley, TEXT_COLOR);
            }
        },
    );
    output.textures_delta.clear();
    let buttons = buttons(&output, Rect::from_min_size(Pos2::ZERO, SCREEN));
    let findings = findings(&buttons, |_| true);
    (buttons, findings)
}

#[test]
fn 가운데에_같은_색으로_그린_버튼은_finding이_없고_아이콘과_글자를_그_버튼에_모은다() {
    let (buttons, findings) = audit(&[painted("Open", Pos2::ZERO, BOX)]);
    assert!(findings.is_empty(), "{findings:#?}");
    assert_eq!(buttons.len(), 1);
    assert_eq!(buttons[0].of_kind(Kind::Icon).count(), 1);
    assert_eq!(buttons[0].of_kind(Kind::Text).count(), 1);
}

#[test]
fn 위에_붙은_내용과_글자와_다른_색의_아이콘과_나란한_버튼의_다른_높이를_각각_찾는다() {
    let top = Painted {
        offset_y: TOP_OFFSET,
        ..painted("Top", Pos2::ZERO, BOX)
    };
    let (_, findings) = audit(&[top]);
    assert!(
        findings.len() == 1 && findings[0].contains("vertical center"),
        "{findings:#?}"
    );

    let dark = Painted {
        icon: Some(OTHER_COLOR),
        ..painted("Dark", Pos2::ZERO, BOX)
    };
    let (_, findings) = audit(&[dark]);
    assert!(
        findings.len() == 1 && findings[0].contains("icon"),
        "{findings:#?}"
    );

    let (_, findings) = audit(&[
        painted("Tall", Pos2::ZERO, BOX),
        painted(
            "Short",
            egui::pos2(BOX.x + GAP, 0.0),
            vec2(BOX.x, SMALL_HEIGHT),
        ),
    ]);
    assert!(
        findings.len() == 2
            && findings[0].contains("vertical center")
            && findings[1].contains("different heights"),
        "{findings:#?}"
    );
}

#[test]
fn 버튼이_아닌_누름_대상은_고른_역할이나_rect로_재고_버튼_훑기는_그_대상을_세지_않는다() {
    const TRIGGER: &str = "Trigger";
    const PRESS: &str = "Press";
    let context = egui::Context::default();
    context.enable_accesskit();
    let trigger = Rect::from_min_size(Pos2::ZERO, BOX);
    let press = Rect::from_min_size(egui::pos2(BOX.x + GAP, 0.0), BOX);
    let mut output = context.run_ui(
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
            ..Default::default()
        },
        |ui| {
            for (label, rect, widget) in [
                (TRIGGER, trigger, WidgetType::ComboBox),
                (PRESS, press, WidgetType::Button),
            ] {
                let response = ui.interact(rect, ui.id().with(label), Sense::click());
                response.widget_info(|| WidgetInfo::labeled(widget, true, label));
                let galley = ui.painter().layout_no_wrap(
                    label.to_owned(),
                    FontId::proportional(FONT),
                    TEXT_COLOR,
                );
                ui.painter()
                    .galley(rect.center() - galley.size() / 2.0, galley, TEXT_COLOR);
            }
        },
    );
    output.textures_delta.clear();
    let screen = Rect::from_min_size(Pos2::ZERO, SCREEN);
    let labels = |found: &[Button]| {
        found
            .iter()
            .map(|button| (button.label.clone(), button.content.len()))
            .collect::<Vec<_>>()
    };
    assert_eq!(labels(&buttons(&output, screen)), [(PRESS.to_owned(), 1)]);
    let triggers = controls(&output, screen, &[Role::ComboBox]);
    assert_eq!(labels(&triggers), [(TRIGGER.to_owned(), 1)]);
    assert!(findings(&triggers, |_| true).is_empty());
    let rows = targets(&output, [(TRIGGER.to_owned(), trigger)]);
    assert_eq!(labels(&rows), [(TRIGGER.to_owned(), 1)]);
    let painted = content(&output, press);
    assert!(
        painted.len() == 1 && painted[0].kind == Kind::Text && press.contains_rect(painted[0].rect),
        "{painted:#?}"
    );
}

#[test]
fn 큰_버튼_안의_작은_버튼_내용은_작은_버튼에만_속한다() {
    let inner = painted("Inner", egui::pos2(20.0, 2.0), vec2(80.0, SMALL_HEIGHT));
    let outer = Painted {
        icon: None,
        ..painted("Outer", Pos2::ZERO, vec2(BOX.x * 2.0, BOX.y))
    };
    let (buttons, _) = audit(&[outer, inner]);
    let count = |label: &str| {
        buttons
            .iter()
            .find(|button| button.label == label)
            .map(|button| button.content.len())
    };
    assert_eq!(count("Inner"), Some(2));
    assert_eq!(count("Outer"), Some(1));
}

const SCROLL_BOX: Vec2 = vec2(200.0, 120.0);
const SCROLL_SALT: &str = "synthetic-audit-scroll";
const SCROLLED_LINES: usize = 20;
const SCROLLED_COLUMNS: usize = 80;
const SCROLLED_GLYPH: &str = "x";
const SETTLE_PASSES: usize = 2;

#[test]
fn 스크롤_영역이_자른_글은_보이는_부분만_재고_스크롤_막대는_내용_묶음에_든다() {
    let text = (0..SCROLLED_LINES)
        .map(|line| format!("{line} {}", SCROLLED_GLYPH.repeat(SCROLLED_COLUMNS)))
        .collect::<Vec<_>>()
        .join("\n");
    let screen = Rect::from_min_size(Pos2::ZERO, SCREEN);
    let scroll_box = Rect::from_center_size(screen.center(), SCROLL_BOX);
    let context = egui::Context::default();
    context.enable_accesskit();
    let mut settled = None;
    for _ in 0..SETTLE_PASSES {
        let mut output = context.run_ui(
            RawInput {
                screen_rect: Some(screen),
                ..Default::default()
            },
            |ui| {
                ui.scope_builder(
                    egui::UiBuilder::new()
                        .max_rect(scroll_box)
                        .layout(egui::Layout::top_down(egui::Align::Min)),
                    |ui| {
                        crate::ui_scroll::show_default(
                            ui,
                            SCROLL_SALT,
                            crate::ui_scroll::Orientation::Both,
                            egui::ScrollArea::both(),
                            |ui| ui.add(egui::Label::new(text.as_str()).extend()),
                        )
                    },
                );
            },
        );
        output.textures_delta.clear();
        settled = Some(output);
    }
    let output = settled.expect("the scroll box is drawn");
    let whole_text = output
        .shapes
        .iter()
        .find_map(|clipped| match &clipped.shape {
            Shape::Text(shape) => Some(shape.galley.rect.translate(shape.pos.to_vec2())),
            _ => None,
        })
        .expect("the text is painted");
    assert!(
        whole_text.width() > scroll_box.width() && whole_text.height() > scroll_box.height(),
        "the whole text overflows the box, so a block of whole shapes is not the box: \
         {whole_text:?} {scroll_box:?}"
    );
    let visible_text = super::painted(&output)
        .into_iter()
        .map(|content| content.rect)
        .reduce(Rect::union)
        .expect("the visible text");
    assert!(
        (visible_text.min - scroll_box.min).abs().max_elem() <= TOLERANCE
            && (scroll_box.max
                - visible_text.max
                - Vec2::splat(crate::ui_scroll::DEFAULT_BAR_SIZE))
            .abs()
            .max_elem()
                <= TOLERANCE,
        "the visible text ends one bar short of the box's right and bottom edges, so the bars \
         complete the block: {visible_text:?} {scroll_box:?}"
    );
    let block = content_block(&output, screen).expect("the scroll box is drawn");
    assert!(
        (block.min - scroll_box.min).abs().max_elem() <= TOLERANCE
            && (block.max - scroll_box.max).abs().max_elem() <= TOLERANCE,
        "the visible text and both bars fill the box: {block:?} {scroll_box:?}"
    );
}
